import 'dart:math' as math;
import 'dart:ui' show Offset, Size;

/// A point or direction in the room frame: X forward (shomen), Y left, Z up
/// (plan.md §2.1). Metres.
class V3 {
  /// Creates a vector.
  const V3(this.x, this.y, this.z);

  /// From the `x, y, z` triple at [i] of a flat list.
  factory V3.at(List<double> flat, int i) =>
      V3(flat[3 * i], flat[3 * i + 1], flat[3 * i + 2]);

  /// Forward.
  final double x;

  /// Left.
  final double y;

  /// Up.
  final double z;

  /// Sum.
  V3 operator +(V3 o) => V3(x + o.x, y + o.y, z + o.z);

  /// Difference.
  V3 operator -(V3 o) => V3(x - o.x, y - o.y, z - o.z);

  /// Scaled copy.
  V3 operator *(double k) => V3(x * k, y * k, z * k);

  /// Dot product.
  double dot(V3 o) => x * o.x + y * o.y + z * o.z;

  /// Cross product.
  V3 cross(V3 o) => V3(y * o.z - z * o.y, z * o.x - x * o.z, x * o.y - y * o.x);

  /// Length.
  double get length => math.sqrt(dot(this));

  /// Unit vector; the zero vector stays zero.
  V3 get unit {
    final l = length;
    return l == 0 ? this : this * (1 / l);
  }
}

/// The named viewpoints of the replay (plan.md §15.7.3).
enum CameraPreset {
  /// From shomen, looking at the user.
  front,

  /// From behind the user, looking at shomen.
  user,

  /// From the user's right side.
  side,

  /// From above, shomen up the screen.
  top,

  /// The user turned the view by hand.
  free,
}

/// An orbit camera around the stick centre.
class OrbitCamera {
  /// Creates a camera. Angles are degrees: [azimuthDeg] runs from the +X axis
  /// towards +Y, [elevationDeg] up from the floor.
  const OrbitCamera({
    required this.azimuthDeg,
    required this.elevationDeg,
    this.distance = 3.2,
    this.fovDeg = 40,
  });

  /// The camera of a [preset]; [free] keeps the given angles.
  factory OrbitCamera.preset(
    CameraPreset preset, {
    double freeAzimuthDeg = 150,
    double freeElevationDeg = 20,
  }) => switch (preset) {
    CameraPreset.front => const OrbitCamera(azimuthDeg: 0, elevationDeg: 8),
    CameraPreset.user => const OrbitCamera(azimuthDeg: 180, elevationDeg: 8),
    CameraPreset.side => const OrbitCamera(azimuthDeg: -90, elevationDeg: 8),
    CameraPreset.top => const OrbitCamera(azimuthDeg: 180, elevationDeg: 89),
    CameraPreset.free => OrbitCamera(
      azimuthDeg: freeAzimuthDeg,
      elevationDeg: freeElevationDeg,
    ),
  };

  /// Heading of the camera around Z.
  final double azimuthDeg;

  /// Height of the camera above the floor.
  final double elevationDeg;

  /// Distance to the stick centre, metres.
  final double distance;

  /// Vertical field of view.
  final double fovDeg;

  /// A copy with other angles, elevation limited to the ends of the orbit.
  OrbitCamera turned({double? azimuthDeg, double? elevationDeg}) => OrbitCamera(
    azimuthDeg: azimuthDeg ?? this.azimuthDeg,
    elevationDeg: (elevationDeg ?? this.elevationDeg).clamp(-89.0, 89.0),
    distance: distance,
    fovDeg: fovDeg,
  );

  V3 get _position {
    final a = azimuthDeg * math.pi / 180;
    final e = elevationDeg * math.pi / 180;
    return V3(
      distance * math.cos(e) * math.cos(a),
      distance * math.cos(e) * math.sin(a),
      distance * math.sin(e),
    );
  }

  /// Where [p] lands on a screen of [size], and how far it is from the camera
  /// (for sizing). `null` when it is behind the camera.
  ({Offset at, double depth})? project(V3 p, Size size) {
    final eye = _position;
    final forward = (eye * -1).unit;
    final right = forward.cross(const V3(0, 0, 1)).unit;
    final up = right.cross(forward);
    final rel = p - eye;
    final depth = rel.dot(forward);
    if (depth <= 0.05) return null;
    final focal = size.height / 2 / math.tan(fovDeg * math.pi / 360);
    return (
      at: Offset(
        size.width / 2 + rel.dot(right) / depth * focal,
        size.height / 2 - rel.dot(up) / depth * focal,
      ),
      depth: depth,
    );
  }
}
