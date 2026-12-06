//! Deterministic synthetic sensor data generated from a known trajectory
//! (plan.md §9: "synthetic ground-truth trajectory"). It is used by the tests
//! of every module and by the pack compiler to build fixtures.

use nalgebra::Matrix3;
use shirotaru_proto::{
    End, IMU_SAMPLES_MAX, ImuPacket, ImuSample, ImuSamples, LEVER_ARM_MM, MagPacket, MagSample,
    MagSamples, Message, SyncQuality,
};

use crate::calib::Calibration;
use crate::session::{EventKind, EventRow, ImuRow, MagRow, SessionData};
use crate::units::{GRAVITY, Quat, Vec3, r_sb, s_to_us};

/// SplitMix64 pseudo-random generator: tiny, fast and reproducible.
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    /// Seeds the generator.
    pub fn new(seed: u64) -> Self {
        Rng(seed)
    }

    /// Next 64 random bits.
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform value in `[0, 1)`.
    pub fn uniform(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Standard normal value (Box–Muller).
    pub fn gauss(&mut self) -> f64 {
        let u1 = self.uniform().max(f64::MIN_POSITIVE);
        let u2 = self.uniform();
        (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos()
    }

    /// Vector of independent normal values with standard deviation `sigma`.
    pub fn gauss_vec(&mut self, sigma: f64) -> Vec3 {
        Vec3::new(self.gauss(), self.gauss(), self.gauss()) * sigma
    }
}

type OrientFn = Box<dyn Fn(f64) -> Quat + Send + Sync>;
type AccelFn = Box<dyn Fn(f64) -> Vec3 + Send + Sync>;

/// A known motion of the stick: orientation (body to room) over time and
/// optionally the linear acceleration of its centre in the room frame.
pub struct Trajectory {
    orient: OrientFn,
    lin_accel: Option<AccelFn>,
}

const DIFF_H: f64 = 1e-4;

impl Trajectory {
    /// A trajectory from an orientation function.
    pub fn new(f: impl Fn(f64) -> Quat + Send + Sync + 'static) -> Self {
        Trajectory {
            orient: Box::new(f),
            lin_accel: None,
        }
    }

    /// Adds linear acceleration of the stick centre, room frame, m/s².
    pub fn with_linear_accel(mut self, f: impl Fn(f64) -> Vec3 + Send + Sync + 'static) -> Self {
        self.lin_accel = Some(Box::new(f));
        self
    }

    /// Holds one orientation.
    pub fn still(q: Quat) -> Self {
        Trajectory::new(move |_| q)
    }

    /// Roll, pitch and yaw as functions of time, `R = Rz(yaw)·Ry(pitch)·Rx(roll)`.
    pub fn euler(f: impl Fn(f64) -> (f64, f64, f64) + Send + Sync + 'static) -> Self {
        Trajectory::new(move |t| {
            let (roll, pitch, yaw) = f(t);
            Quat::from_euler_angles(roll, pitch, yaw)
        })
    }

    /// Slow, wide rotations that visit nearly every orientation.
    pub fn tumble() -> Self {
        Trajectory::euler(|t| {
            (
                1.4 * (0.9 * t).sin() + 0.8 * (0.31 * t).cos(),
                1.2 * (0.63 * t + 1.0).sin() + 0.9 * (0.23 * t).sin(),
                2.0 * (0.41 * t).sin() + 0.6 * (1.3 * t).cos(),
            )
        })
    }

    /// Fast thrust-like motion: pitch and yaw swings up to a few hundred °/s.
    pub fn thrusts() -> Self {
        Trajectory::euler(|t| {
            (
                0.3 * (1.7 * t).sin(),
                0.5 * (2.1 * t).sin(),
                0.8 * (1.1 * t).sin(),
            )
        })
    }

    /// Long-axis elevation in degrees through `(time s, elevation °)` knots,
    /// eased between knots, level heading and no roll. Holds the first and
    /// last value outside the knots.
    pub fn elevation_profile(knots: Vec<(f64, f64)>) -> Self {
        Trajectory::euler(move |t| {
            let e = profile_value(&knots, t).to_radians();
            (0.0, -e, 0.0)
        })
    }

    /// Orientation, body to room.
    pub fn orientation(&self, t: f64) -> Quat {
        (self.orient)(t)
    }

    /// Angular velocity in the body frame, rad/s (central difference).
    pub fn omega_body(&self, t: f64) -> Vec3 {
        let a = self.orientation(t - DIFF_H);
        let b = self.orientation(t + DIFF_H);
        (a.inverse() * b).scaled_axis() / (2.0 * DIFF_H)
    }

    /// Angular acceleration in the body frame, rad/s².
    pub fn alpha_body(&self, t: f64) -> Vec3 {
        let h = 1e-3;
        (self.omega_body(t + h) - self.omega_body(t - h)) / (2.0 * h)
    }

    /// Linear acceleration of the centre, room frame.
    pub fn linear_accel(&self, t: f64) -> Vec3 {
        self.lin_accel.as_ref().map_or_else(Vec3::zeros, |f| f(t))
    }

    /// Specific force at body position `r` (metres), body frame.
    pub fn specific_force(&self, t: f64, r: &Vec3) -> Vec3 {
        let q = self.orientation(t);
        let omega = self.omega_body(t);
        let alpha = self.alpha_body(t);
        let f_room = self.linear_accel(t) + Vec3::new(0.0, 0.0, GRAVITY);
        q.inverse() * f_room + alpha.cross(r) + omega.cross(&omega.cross(r))
    }
}

fn profile_value(knots: &[(f64, f64)], t: f64) -> f64 {
    let Some(&(t0, v0)) = knots.first() else {
        return 0.0;
    };
    if t <= t0 {
        return v0;
    }
    for pair in knots.windows(2) {
        let (ta, va) = pair[0];
        let (tb, vb) = pair[1];
        if t <= tb {
            let u = ((t - ta) / (tb - ta)).clamp(0.0, 1.0);
            let s = u * u * (3.0 - 2.0 * u);
            return va + (vb - va) * s;
        }
    }
    knots.last().map_or(v0, |k| k.1)
}

/// Settings of the simulated sensors.
#[derive(Debug, Clone)]
pub struct SimConfig {
    /// Length of the recording in seconds.
    pub duration_s: f64,
    /// IMU rate in Hz.
    pub imu_hz: f64,
    /// Magnetometer rate in Hz.
    pub mag_hz: f64,
    /// Sample-time offset of the blue end against the red end, seconds.
    pub blue_offset_s: f64,
    /// Earth field in the room frame, µT.
    pub field_room_ut: Vec3,
    /// Initial gyro bias per end, °/s (body frame).
    pub gyro_bias_dps: [Vec3; 2],
    /// Gyro bias random walk, °/s per √s.
    pub gyro_bias_walk: f64,
    /// Gyro white noise, °/s.
    pub gyro_noise_dps: f64,
    /// Accelerometer white noise, m/s².
    pub accel_noise: f64,
    /// Magnetometer white noise, µT.
    pub mag_noise_ut: f64,
    /// Hard-iron offset per end, counts.
    pub hard_iron: [Vec3; 2],
    /// Soft-iron matrix per end (symmetric, near determinant 1).
    pub soft_iron: [Matrix3<f64>; 2],
    /// Disturbance window `(start s, end s)` and the room-frame field added to
    /// each end, µT.
    pub disturbance: Option<((f64, f64), [Vec3; 2])>,
    /// µT per count of the magnetometers.
    pub ut_per_lsb: f64,
    /// Random seed.
    pub seed: u64,
}

impl SimConfig {
    /// Perfect sensors: no noise, no bias, no iron effects.
    pub fn ideal(duration_s: f64) -> Self {
        SimConfig {
            duration_s,
            imu_hz: 104.0,
            mag_hz: 50.0,
            blue_offset_s: 0.0,
            field_room_ut: earth_field(50.0, 73.0),
            gyro_bias_dps: [Vec3::zeros(); 2],
            gyro_bias_walk: 0.0,
            gyro_noise_dps: 0.0,
            accel_noise: 0.0,
            mag_noise_ut: 0.0,
            hard_iron: [Vec3::zeros(); 2],
            soft_iron: [Matrix3::identity(); 2],
            disturbance: None,
            ut_per_lsb: crate::units::STANDARD_MAG_UT_PER_LSB,
            seed: 1,
        }
    }

    /// The test set of plan.md Phase 2: noise, ≈0.1 °/s bias random walk,
    /// hard and soft iron, offset sample instants.
    pub fn realistic(duration_s: f64, seed: u64) -> Self {
        let mut cfg = SimConfig::ideal(duration_s);
        cfg.seed = seed;
        cfg.blue_offset_s = 0.0037;
        cfg.gyro_bias_dps = [Vec3::new(0.3, -0.2, 0.15), Vec3::new(-0.25, 0.1, -0.2)];
        cfg.gyro_bias_walk = 0.01;
        cfg.gyro_noise_dps = 0.15;
        cfg.accel_noise = 0.03;
        cfg.mag_noise_ut = 0.15;
        cfg.hard_iron = [
            Vec3::new(800.0, -450.0, 300.0),
            Vec3::new(-500.0, 600.0, -250.0),
        ];
        cfg.soft_iron = [
            Matrix3::new(1.08, 0.04, 0.0, 0.04, 0.95, -0.02, 0.0, -0.02, 0.97),
            Matrix3::new(0.93, -0.03, 0.02, -0.03, 1.06, 0.0, 0.02, 0.0, 1.01),
        ];
        cfg
    }
}

/// Earth field with `magnitude` µT and `dip_deg` below the horizon, pointing
/// at "north" := +X (shomen) of the room frame.
pub fn earth_field(magnitude: f64, dip_deg: f64) -> Vec3 {
    let dip = dip_deg.to_radians();
    Vec3::new(magnitude * dip.cos(), 0.0, -magnitude * dip.sin())
}

/// One raw IMU sample with its time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RawImu {
    /// Time in microseconds.
    pub t_us: i64,
    /// Source end.
    pub end: End,
    /// Raw counts, wire order.
    pub raw: ImuSample,
}

/// One raw magnetometer sample with its time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RawMag {
    /// Time in microseconds.
    pub t_us: i64,
    /// Source end.
    pub end: End,
    /// Raw counts.
    pub raw: MagSample,
}

/// Raw sensor streams and the true gyro biases they contain.
#[derive(Debug, Clone)]
pub struct Simulated {
    /// IMU samples of both ends, sorted by time.
    pub imu: Vec<RawImu>,
    /// Magnetometer samples of both ends, sorted by time.
    pub mag: Vec<RawMag>,
    /// True gyro bias at the end of the run per end, rad/s, body frame.
    pub final_bias: [Vec3; 2],
}

fn clamp_i16(v: f64) -> i16 {
    v.round().clamp(f64::from(i16::MIN), f64::from(i16::MAX)) as i16
}

/// Runs the sensor models over `traj`.
pub fn simulate(traj: &Trajectory, cfg: &SimConfig) -> Simulated {
    let mut rng = Rng::new(cfg.seed);
    let lever = f64::from(LEVER_ARM_MM) / 1000.0;
    let scale = crate::units::ImuScale::STANDARD;
    let mut bias = [
        cfg.gyro_bias_dps[0] * std::f64::consts::PI / 180.0,
        cfg.gyro_bias_dps[1] * std::f64::consts::PI / 180.0,
    ];
    let mut imu = Vec::new();
    let mut mag = Vec::new();
    let dt = 1.0 / cfg.imu_hz;
    let n_imu = (cfg.duration_s * cfg.imu_hz) as usize;
    for k in 0..n_imu {
        for end in End::ALL {
            let i = end.index();
            let offset = if end == End::Blue {
                cfg.blue_offset_s
            } else {
                0.0
            };
            let t = k as f64 * dt + offset;
            let r = Vec3::new(if end == End::Red { lever } else { -lever }, 0.0, 0.0);
            bias[i] += rng.gauss_vec(cfg.gyro_bias_walk * dt.sqrt() * std::f64::consts::PI / 180.0);
            let omega = traj.omega_body(t)
                + bias[i]
                + rng.gauss_vec(cfg.gyro_noise_dps * std::f64::consts::PI / 180.0);
            let force = traj.specific_force(t, &r) + rng.gauss_vec(cfg.accel_noise);
            let to_sensor = r_sb(end).transpose();
            let g = to_sensor * omega / scale.gyro_rads_per_lsb;
            let a = to_sensor * force / scale.accel_mps2_per_lsb;
            imu.push(RawImu {
                t_us: s_to_us(t),
                end,
                raw: [
                    clamp_i16(g.x),
                    clamp_i16(g.y),
                    clamp_i16(g.z),
                    clamp_i16(a.x),
                    clamp_i16(a.y),
                    clamp_i16(a.z),
                ],
            });
        }
    }
    let n_mag = (cfg.duration_s * cfg.mag_hz) as usize;
    for k in 0..n_mag {
        for end in End::ALL {
            let i = end.index();
            let offset = if end == End::Blue {
                cfg.blue_offset_s
            } else {
                0.0
            };
            let t = k as f64 / cfg.mag_hz + offset;
            let q = traj.orientation(t);
            let mut field_room = cfg.field_room_ut;
            if let Some(((from, to), added)) = &cfg.disturbance
                && t >= *from
                && t < *to
            {
                field_room += added[i];
            }
            let body = q.inverse() * field_room + rng.gauss_vec(cfg.mag_noise_ut);
            let sensor_counts = r_sb(end).transpose() * body / cfg.ut_per_lsb;
            let inv = cfg.soft_iron[i]
                .try_inverse()
                .unwrap_or_else(Matrix3::identity);
            let raw = inv * sensor_counts + cfg.hard_iron[i];
            mag.push(RawMag {
                t_us: s_to_us(t),
                end,
                raw: [clamp_i16(raw.x), clamp_i16(raw.y), clamp_i16(raw.z)],
            });
        }
    }
    imu.sort_by_key(|r| r.t_us);
    mag.sort_by_key(|r| r.t_us);
    Simulated {
        imu,
        mag,
        final_bias: bias,
    }
}

impl Simulated {
    /// Calibrated session rows, using `cal` to convert the raw counts.
    pub fn to_session(&self, cal: &Calibration) -> SessionData {
        let imu = self
            .imu
            .iter()
            .map(|s| {
                let (a, g) = cal.imu_to_body(s.end, s.raw);
                ImuRow {
                    t_us: s.t_us,
                    end: s.end,
                    raw: Some(s.raw),
                    accel: a.into(),
                    gyro: g.into(),
                    clipped: s.raw.iter().any(|v| *v == i16::MAX || *v == i16::MIN),
                }
            })
            .collect();
        let mag = self
            .mag
            .iter()
            .map(|s| MagRow {
                t_us: s.t_us,
                end: s.end,
                raw: Some(s.raw),
                field_ut: cal.mag_to_body(s.end, s.raw).into(),
                overflow: false,
            })
            .collect();
        SessionData {
            imu,
            mag,
            events: Vec::new(),
        }
    }
}

impl Simulated {
    /// Packs the raw samples into wire messages like the gateway would:
    /// `imu_batch` IMU samples or 5 magnetometer samples per packet, one
    /// per-end counter shared by both kinds, sorted by packet time.
    pub fn packetize(&self, imu_batch: usize, stick_id: u8) -> Vec<Message> {
        let mut packets: Vec<(i64, End, Message)> = Vec::new();
        for end in End::ALL {
            let imu: Vec<&RawImu> = self.imu.iter().filter(|s| s.end == end).collect();
            for chunk in imu.chunks(imu_batch.clamp(1, IMU_SAMPLES_MAX)) {
                let samples: ImuSamples = chunk.iter().map(|s| s.raw).collect();
                packets.push((
                    chunk[0].t_us,
                    end,
                    Message::ImuPacket(ImuPacket {
                        end,
                        stick_id,
                        seq: 0,
                        t_us: chunk[0].t_us as u64,
                        odr_hz_x100: 10_400,
                        sync: SyncQuality::Ok,
                        clipping: u8::from(
                            chunk
                                .iter()
                                .any(|s| s.raw.iter().any(|v| *v == i16::MAX || *v == i16::MIN)),
                        ),
                        samples,
                    }),
                ));
            }
            let mag: Vec<&RawMag> = self.mag.iter().filter(|s| s.end == end).collect();
            for chunk in mag.chunks(5) {
                let samples: MagSamples = chunk.iter().map(|s| s.raw).collect();
                packets.push((
                    chunk[0].t_us,
                    end,
                    Message::MagPacket(MagPacket {
                        end,
                        stick_id,
                        seq: 0,
                        t_us: chunk[0].t_us as u64,
                        odr_hz_x100: 5_000,
                        status: 0,
                        samples,
                    }),
                ));
            }
        }
        packets.sort_by_key(|p| p.0);
        let mut counters = [0u32; 2];
        packets
            .into_iter()
            .map(|(_, end, mut msg)| {
                let seq = counters[end.index()];
                counters[end.index()] += 1;
                match &mut msg {
                    Message::ImuPacket(p) => p.seq = seq,
                    Message::MagPacket(p) => p.seq = seq,
                    _ => {}
                }
                msg
            })
            .collect()
    }
}

/// A [`SessionData`] with a `session_zero` event at time 0.
pub fn with_session_zero(mut data: SessionData) -> SessionData {
    data.events.insert(
        0,
        EventRow {
            t_us: 0,
            kind: EventKind::SessionZero,
        },
    );
    data
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::angle_between;

    #[test]
    fn rng_is_reproducible_and_roughly_normal() {
        let mut a = Rng::new(7);
        let mut b = Rng::new(7);
        assert_eq!(a.next_u64(), b.next_u64());
        let mut r = Rng::new(42);
        let n = 20000;
        let xs: Vec<f64> = (0..n).map(|_| r.gauss()).collect();
        let mean = xs.iter().sum::<f64>() / n as f64;
        let var = xs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n as f64;
        assert!(mean.abs() < 0.03, "mean {mean}");
        assert!((var - 1.0).abs() < 0.05, "var {var}");
        let u: Vec<f64> = (0..1000).map(|_| r.uniform()).collect();
        assert!(u.iter().all(|v| (0.0..1.0).contains(v)));
        let v = r.gauss_vec(0.0);
        assert_eq!(v, Vec3::zeros());
    }

    #[test]
    fn still_sticks_read_gravity_on_body_z() {
        let traj = Trajectory::still(Quat::identity());
        let out = simulate(&traj, &SimConfig::ideal(1.0));
        assert_eq!(out.imu.len(), 2 * 104);
        assert_eq!(out.mag.len(), 2 * 50);
        let cal = Calibration::standard();
        let session = out.to_session(&cal);
        for row in &session.imu {
            assert!((row.accel[2] - GRAVITY).abs() < 0.01, "{row:?}");
            assert!(row.gyro.iter().all(|g| g.abs() < 1e-9));
            assert!(!row.clipped);
        }
        let m = Vec3::from(session.mag[0].field_ut);
        assert!((m.norm() - 50.0).abs() < 0.05);
        assert!(session.check_monotonic().is_ok());
    }

    #[test]
    fn omega_matches_a_constant_spin() {
        let traj = Trajectory::euler(|t| (0.0, 0.0, 0.5 * t));
        let w = traj.omega_body(3.0);
        assert!((w - Vec3::new(0.0, 0.0, 0.5)).norm() < 1e-6);
        assert!(traj.alpha_body(3.0).norm() < 1e-4);
    }

    #[test]
    fn rotation_about_the_centre_gives_zero_net_force_in_the_mean() {
        // Spin about body Z: each tip sees centripetal force, equal and
        // opposite along X, so the mean is gravity only (plan.md Phase 2).
        let traj = Trajectory::euler(|t| (0.0, 0.0, 2.0 * t));
        let red = traj.specific_force(1.0, &Vec3::new(0.88, 0.0, 0.0));
        let blue = traj.specific_force(1.0, &Vec3::new(-0.88, 0.0, 0.0));
        let mean = (red + blue) / 2.0;
        assert!((mean - Vec3::new(0.0, 0.0, GRAVITY)).norm() < 1e-6);
        assert!(
            (red.x - (-4.0 * 0.88)).abs() < 1e-4,
            "centripetal points to the centre"
        );
    }

    #[test]
    fn elevation_profile_eases_between_knots() {
        let traj = Trajectory::elevation_profile(vec![(1.0, 0.0), (2.0, 30.0)]);
        let elev = |t: f64| {
            let d = traj.orientation(t) * Vec3::x();
            d.z.asin().to_degrees()
        };
        assert!(elev(0.0).abs() < 1e-9);
        assert!((elev(1.5) - 15.0).abs() < 1e-6);
        assert!((elev(3.0) - 30.0).abs() < 1e-9);
        assert_eq!(profile_value(&[], 1.0), 0.0);
    }

    #[test]
    fn disturbance_changes_the_field_inside_the_window_only() {
        let mut cfg = SimConfig::ideal(2.0);
        cfg.disturbance = Some(((0.5, 1.0), [Vec3::new(0.0, 20.0, 0.0), Vec3::zeros()]));
        let out = simulate(&Trajectory::still(Quat::identity()), &cfg);
        let cal = Calibration::standard();
        let s = out.to_session(&cal);
        let at = |t_s: f64, end: End| {
            let r = s.mag_of(end).find(|r| r.t_us >= s_to_us(t_s)).unwrap();
            Vec3::from(r.field_ut)
        };
        let clean = at(0.2, End::Red);
        let disturbed = at(0.7, End::Red);
        assert!(angle_between(&clean, &disturbed) > 0.1);
        assert!((at(0.7, End::Blue) - at(0.2, End::Blue)).norm() < 0.05);
    }

    #[test]
    fn extreme_rates_clip_to_full_scale() {
        let traj = Trajectory::euler(|t| (60.0 * t, 0.0, 0.0));
        let out = simulate(&traj, &SimConfig::ideal(0.2));
        let s = out.to_session(&Calibration::standard());
        assert!(s.imu.iter().any(|r| r.clipped));
    }

    #[test]
    fn session_zero_helper_prepends_the_event() {
        let s = with_session_zero(SessionData::default());
        assert_eq!(s.events.len(), 1);
        assert_eq!(s.events[0].kind, EventKind::SessionZero);
    }

    #[test]
    fn realistic_config_produces_bias_and_distortion() {
        let out = simulate(
            &Trajectory::still(Quat::identity()),
            &SimConfig::realistic(5.0, 3),
        );
        let mean_gyro: f64 = out
            .imu
            .iter()
            .filter(|r| r.end == End::Red)
            .map(|r| f64::from(r.raw[0]))
            .sum::<f64>()
            / 520.0;
        assert!(
            mean_gyro > 1.0,
            "red gyro X bias must show up in the counts"
        );
        assert!(out.final_bias[0].norm() > 0.0);
    }
}
