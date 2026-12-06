//! Chart downsampling: LTTB for 2-D time series, Ramer–Douglas–Peucker and
//! uniform decimation for the 3-D trail (plan.md Phase 2).
//!
//! All functions return indices into the input, strictly increasing and
//! always including the first and last point.

use crate::units::Vec3;

/// Evenly spaced indices, at most `max` of them, including both ends.
pub fn uniform_decimate(n: usize, max: usize) -> Vec<usize> {
    if n == 0 {
        return Vec::new();
    }
    if max >= n {
        return (0..n).collect();
    }
    if max <= 1 {
        return vec![0];
    }
    let mut out: Vec<usize> = (0..max)
        .map(|i| (i as f64 * (n - 1) as f64 / (max - 1) as f64).round() as usize)
        .collect();
    out.dedup();
    out
}

/// Largest-Triangle-Three-Buckets (Steinarsson 2013) over `(x, y)` points,
/// keeping `threshold` of them. `x` must be non-decreasing.
pub fn lttb(points: &[(f64, f64)], threshold: usize) -> Vec<usize> {
    let n = points.len();
    if threshold >= n || n < 3 {
        return (0..n).collect();
    }
    if threshold < 3 {
        return if threshold == 0 {
            Vec::new()
        } else {
            uniform_decimate(n, threshold)
        };
    }
    let mut out = Vec::with_capacity(threshold);
    out.push(0);
    let every = (n - 2) as f64 / (threshold - 2) as f64;
    let mut a = 0usize;
    for i in 0..threshold - 2 {
        let start = ((i + 1) as f64 * every) as usize + 1;
        let end = (((i + 2) as f64 * every) as usize + 1).min(n);
        let (avg_x, avg_y) = {
            let slice = &points[start..end];
            let len = slice.len() as f64;
            (
                slice.iter().map(|p| p.0).sum::<f64>() / len,
                slice.iter().map(|p| p.1).sum::<f64>() / len,
            )
        };
        let range_start = (i as f64 * every) as usize + 1;
        let range_end = start;
        let (ax, ay) = points[a];
        let mut best = range_start;
        let mut best_area = -1.0;
        for (offset, p) in points[range_start..range_end].iter().enumerate() {
            let area = ((ax - avg_x) * (p.1 - ay) - (ax - p.0) * (avg_y - ay)).abs();
            if area > best_area {
                best_area = area;
                best = range_start + offset;
            }
        }
        out.push(best);
        a = best;
    }
    out.push(n - 1);
    out
}

fn point_to_segment(p: &Vec3, a: &Vec3, b: &Vec3) -> f64 {
    let ab = b - a;
    let len2 = ab.norm_squared();
    if len2 < 1e-24 {
        return (p - a).norm();
    }
    let t = ((p - a).dot(&ab) / len2).clamp(0.0, 1.0);
    (p - (a + ab * t)).norm()
}

/// Ramer–Douglas–Peucker in 3-D with tolerance `epsilon`. Iterative, so long
/// inputs cannot overflow the stack.
pub fn rdp3d(points: &[Vec3], epsilon: f64) -> Vec<usize> {
    let n = points.len();
    if n <= 2 {
        return (0..n).collect();
    }
    let mut keep = vec![false; n];
    keep[0] = true;
    keep[n - 1] = true;
    let mut stack = vec![(0usize, n - 1)];
    while let Some((lo, hi)) = stack.pop() {
        if hi <= lo + 1 {
            continue;
        }
        let mut far = lo;
        let mut far_d = -1.0;
        for i in lo + 1..hi {
            let d = point_to_segment(&points[i], &points[lo], &points[hi]);
            if d > far_d {
                far_d = d;
                far = i;
            }
        }
        if far_d > epsilon {
            keep[far] = true;
            stack.push((lo, far));
            stack.push((far, hi));
        }
    }
    keep.iter()
        .enumerate()
        .filter_map(|(i, k)| k.then_some(i))
        .collect()
}

/// Simplifies a 3-D trail to at most `max_points`, using the smallest RDP
/// tolerance that fits and falling back to uniform decimation.
pub fn decimate_trail(points: &[Vec3], max_points: usize) -> Vec<usize> {
    let n = points.len();
    if n <= max_points || n <= 2 {
        return (0..n).collect();
    }
    if max_points < 2 {
        return uniform_decimate(n, max_points);
    }
    let extent = points
        .iter()
        .fold(0.0f64, |m, p| m.max((p - points[0]).norm()))
        .max(1e-9);
    let (mut lo, mut hi) = (0.0, extent * 2.0);
    for _ in 0..30 {
        let mid = (lo + hi) / 2.0;
        if rdp3d(points, mid).len() > max_points {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let kept = rdp3d(points, hi);
    if kept.len() <= max_points {
        kept
    } else {
        uniform_decimate(n, max_points)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn increasing(v: &[usize]) -> bool {
        v.windows(2).all(|w| w[0] < w[1])
    }

    #[test]
    fn uniform_decimation_keeps_both_ends() {
        assert!(uniform_decimate(0, 5).is_empty());
        assert_eq!(uniform_decimate(5, 10), vec![0, 1, 2, 3, 4]);
        assert_eq!(uniform_decimate(100, 1), vec![0]);
        assert_eq!(uniform_decimate(100, 0), vec![0]);
        let d = uniform_decimate(1000, 11);
        assert_eq!(d.len(), 11);
        assert_eq!((d[0], d[10]), (0, 999));
        assert!(increasing(&d));
        let two = uniform_decimate(1000, 2);
        assert_eq!(two, vec![0, 999]);
    }

    #[test]
    fn lttb_keeps_the_count_the_ends_and_the_peaks() {
        let n = 2000;
        let mut pts: Vec<(f64, f64)> = (0..n)
            .map(|i| (i as f64, (i as f64 * 0.01).sin()))
            .collect();
        pts[777].1 = 25.0;
        pts[1500].1 = -25.0;
        let idx = lttb(&pts, 100);
        assert_eq!(idx.len(), 100);
        assert_eq!((idx[0], idx[99]), (0, n - 1));
        assert!(increasing(&idx));
        assert!(idx.contains(&777) && idx.contains(&1500), "spikes survive");
    }

    #[test]
    fn lttb_handles_small_and_degenerate_inputs() {
        let pts: Vec<(f64, f64)> = (0..10).map(|i| (i as f64, i as f64)).collect();
        assert_eq!(lttb(&pts, 10), (0..10).collect::<Vec<_>>());
        assert_eq!(lttb(&pts, 50), (0..10).collect::<Vec<_>>());
        assert!(lttb(&pts, 0).is_empty());
        assert_eq!(lttb(&pts, 2), vec![0, 9]);
        assert_eq!(lttb(&pts, 1), vec![0]);
        assert_eq!(lttb(&pts[..2], 5), vec![0, 1]);
        assert!(lttb(&[], 5).is_empty());
        let flat: Vec<(f64, f64)> = (0..100).map(|i| (i as f64, 1.0)).collect();
        let idx = lttb(&flat, 10);
        assert_eq!(idx.len(), 10);
        assert!(increasing(&idx));
    }

    #[test]
    fn rdp_drops_collinear_points_and_keeps_corners() {
        let mut pts = Vec::new();
        for i in 0..=10 {
            pts.push(Vec3::new(i as f64, 0.0, 0.0));
        }
        for i in 1..=10 {
            pts.push(Vec3::new(10.0, i as f64, 0.0));
        }
        let kept = rdp3d(&pts, 1e-6);
        assert_eq!(kept, vec![0, 10, 20]);
        assert_eq!(rdp3d(&pts[..2], 0.1), vec![0, 1]);
        assert!(rdp3d(&[], 0.1).is_empty());
        let loose = rdp3d(&pts, 100.0);
        assert_eq!(loose, vec![0, 20]);
        let same = vec![Vec3::zeros(); 5];
        assert_eq!(
            rdp3d(&same, 0.1),
            vec![0, 4],
            "a closed loop of one point collapses"
        );
        let closed = vec![Vec3::zeros(), Vec3::x(), Vec3::y(), Vec3::zeros()];
        assert_eq!(
            rdp3d(&closed, 0.1).len(),
            4,
            "start == end uses point distance"
        );
    }

    #[test]
    fn trail_decimation_respects_the_limit() {
        let pts: Vec<Vec3> = (0..5000)
            .map(|i| {
                let t = i as f64 * 0.01;
                Vec3::new(t.cos(), t.sin(), 0.1 * t)
            })
            .collect();
        for max in [50, 200, 1000] {
            let idx = decimate_trail(&pts, max);
            assert!(idx.len() <= max, "{} > {max}", idx.len());
            assert!(idx.len() > max / 3);
            assert_eq!((idx[0], *idx.last().unwrap()), (0, 4999));
            assert!(increasing(&idx));
        }
        assert_eq!(decimate_trail(&pts[..10], 100).len(), 10);
        assert_eq!(decimate_trail(&pts, 1), vec![0]);
        assert_eq!(decimate_trail(&pts[..1], 0).len(), 1);
        // A straight line has nothing to keep but its ends.
        let line: Vec<Vec3> = (0..500).map(|i| Vec3::new(i as f64, 0.0, 0.0)).collect();
        assert_eq!(decimate_trail(&line, 10), vec![0, 499]);
    }
}
