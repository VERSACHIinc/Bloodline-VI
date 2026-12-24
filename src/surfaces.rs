// SPDX-License-Identifier: GPL-3.0-or-later
#[cfg(windows)]
use crate::{Api, DECAL, HEIGHT, PROBE, RESULT};
use crate::{Impact, hash, unpack, valid_position};

type Point = [f32; 3];

pub(super) fn bits(n: f32) -> u64 {
    n.to_bits() as u64
}

pub(super) fn pack([x, y, z]: Point) -> [u64; 2] {
    [bits(x) | (bits(y) << 32), bits(z)]
}

fn direction(start: Point, eye: Point) -> Option<[f32; 3]> {
    let [x, y] = [start[0] - eye[0], start[1] - eye[1]];
    let squared = x * x + y * y;
    if !(0.0625..=10000.).contains(&squared) {
        return None;
    }
    let mut length = x.abs().max(y.abs());
    for _ in 0..3 {
        length = (length + squared / length) * 0.5;
    }
    Some([x / length, y / length, length])
}

pub struct Spray {
    center: Point,
    source: Option<Point>,
    axis: [f32; 2],
    seed: u32,
    spread: f32,
}

impl Spray {
    pub fn shape(&mut self, spread: f32, bone: Option<u32>) {
        self.spread = spread;
        if let Some(id) = bone {
            if crate::injury::leg(id) {
                self.spread *= 0.78;
            } else if [
                "skel_l_upperarm",
                "skel_r_upperarm",
                "skel_l_forearm",
                "skel_r_forearm",
            ]
            .iter()
            .any(|name| hash(name) as u32 == id)
            {
                self.spread *= 1.15;
            }
        }
    }

    fn probe(&self, scale: f32) -> Option<Probe> {
        Probe::new(self.center, self.source?, scale)
    }

    pub fn new(origin: [u64; 2], from: Option<[u64; 2]>, seed: u32) -> Self {
        let center = unpack(origin);
        let source = from.map(unpack);
        let axis = source
            .and_then(|p| direction(center, p))
            .map(|[x, y, _]| [x, y])
            .unwrap_or([[1., 0.], [0., 1.], [-1., 0.], [0., -1.]][(seed & 3) as usize]);
        Self {
            center,
            source,
            axis,
            seed,
            spread: 1.,
        }
    }
}

fn noise(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9e37_79b9) ^ 0x85eb_ca6b;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2c1b_3c6d);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297a_2d39);
    x ^= x >> 15;
    (x >> 8) as f32 / (1u32 << 24) as f32
}

pub(super) fn floor_decal(at: Point, size: f32, life: f32) -> [u64; 20] {
    let [xy, z] = pack(at);
    let [dir, down] = pack([0., 0., -1.]);
    let size = size.clamp(0.04, 1.6);
    [
        hash("blood"),
        xy,
        z,
        0,
        0,
        dir,
        down,
        bits(size),
        bits(size * 0.85),
        bits(1.),
        bits(1.),
        bits(1.),
        bits(1.),
        bits(life),
        0,
        0,
        0,
        0,
        0,
        0,
    ]
}

fn drop_mark(
    impact: &Impact,
    height: f32,
    scale: f32,
    spray: &Spray,
    i: usize,
    n: usize,
    life: f32,
) -> Option<[u64; 20]> {
    if i >= n || !(0.0..=2.5).contains(&height) || !valid_position(impact.position) {
        return None;
    }
    let [_, _, z] = unpack(impact.position);
    let [x, y, _] = spray.center;
    let seed = spray.seed ^ (i as u32).wrapping_mul(0x27d4_eb2d);
    let (r1, r2, r3) = (noise(seed), noise(seed ^ 0x51ed), noise(seed ^ 0xa3c1));
    let t = (i as f32 + 0.3 + 0.4 * r1) / n as f32;
    let mut along = spray.spread * (0.08 + 1.5 * t * t + 0.25 * t) * (0.85 + 0.3 * r2);
    let side = (r3 - 0.5) * (0.3 + 0.7 * t) * along;
    if i % 5 == 4 {
        along *= -0.28;
    }
    let dead = if impact.hit.health == 0 { 1.25 } else { 1. };
    let size = scale * dead * (0.3 - 0.2 * t) * (0.75 + 0.5 * noise(seed ^ 0x77));
    let [fx, fy] = spray.axis;
    Some(floor_decal(
        [x + fx * along - fy * side, y + fy * along + fx * side, z - height + 0.02],
        size,
        life,
    ))
}

#[derive(Clone, Copy, Default)]
struct Probe {
    handle: u32,
    start: Point,
    delta: Point,
    scale: f32,
    life: f32,
    age: u8,
}

impl Probe {
    fn new(start: Point, eye: Point, scale: f32) -> Option<Self> {
        let [x, y, length] = direction(start, eye)?;
        let delta = [
            x * 5.,
            y * 5.,
            ((start[2] - eye[2]) * 5. / length).clamp(-1.5, 1.5),
        ];
        Some(Self {
            start,
            delta,
            scale,
            ..Self::default()
        })
    }

    fn args(&self, [lo, hi]: crate::Ped) -> [u64; 8] {
        let [a, b] = pack(self.start);
        let [c, d] = pack(core::array::from_fn(|i| self.start[i] + self.delta[i]));
        [a, b, c, d, 1, lo, hi, 7]
    }

    fn fan(self, reach: f32) -> [Self; 5] {
        let [x, y, z] = self.delta.map(|d| d * reach / 5.);
        let side = |along: f32, angle: f32, rise: f32, size: f32| Self {
            delta: [
                x * along - y * angle,
                y * along + x * angle,
                z + rise * reach / 5.,
            ],
            scale: self.scale * size,
            ..self
        };
        [
            side(1., 0., 0., 1.),
            side(0.96, -0.24, 0.4, 0.42),
            side(0.96, 0.27, -0.65, 0.28),
            side(0.91, -0.4, -0.75, 0.21),
            side(0.91, 0.39, 0.7, 0.16),
        ]
    }

    fn completed(&mut self, status: Option<u32>, enabled: bool) -> bool {
        self.age = if enabled {
            self.age.saturating_add(1)
        } else {
            u8::MAX
        };
        if status == Some(1) && self.age < 8 {
            return false;
        }
        self.handle = 0;
        status == Some(2) && self.age <= 8
    }

    fn wall(&self, point: OutVector, normal: OutVector) -> Option<[u64; 20]> {
        let padded = point.padded();
        if padded != normal.padded() {
            return None;
        }
        let p = point.read(padded);
        let n = normal.read(padded);
        let dot = |a: Point, b: Point| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        if !valid_position(pack(p)) || !(0.85..=1.15).contains(&dot(n, n)) || n[2].abs() > 0.6 {
            return None;
        }
        let v: Point = core::array::from_fn(|i| p[i] - self.start[i]);
        let t = dot(v, self.delta) / dot(self.delta, self.delta);
        let off = core::array::from_fn(|i| v[i] - self.delta[i] * t);
        if !(0.01..=1.01).contains(&t) || dot(off, off) > 0.0225 || dot(n, self.delta) >= -0.1 {
            return None;
        }
        let [xy, z] = pack(p);
        let [dir, up] = pack(n.map(|v| -v));
        let width = self.scale * 0.72;
        Some([
            hash("blood"),
            xy,
            z,
            0,
            0,
            dir,
            up,
            bits(width),
            bits(width * 0.8),
            bits(1.),
            bits(1.),
            bits(1.),
            bits(1.),
            bits(if self.life > 0. { self.life } else { 45. }),
            0,
            0,
            0,
            0,
            0,
            0,
        ])
    }
}

#[derive(Clone, Copy, Default)]
#[repr(C, align(16))]
struct OutVector([u64; 4]);

impl OutVector {
    const EMPTY: Self = Self([0, 0, u64::MAX, 0]);

    fn padded(self) -> bool {
        self.0[2] != u64::MAX
    }

    fn read(self, padded: bool) -> Point {
        let [a, b, c, _] = self.0;
        if padded {
            [a, b, c].map(|v| f32::from_bits(v as u32))
        } else {
            unpack([a, b])
        }
    }
}

#[cfg(windows)]
#[derive(Default)]
pub struct Marks {
    probes: [Probe; 8],
    logged_floor: bool,
    logged_wall: bool,
    logged_rejection: bool,
    logged_probe: bool,
    logged_hit: bool,
    logged_failed_probe: bool,
    invalid: bool,
    expired: bool,
    missed: bool,
    skipped: bool,
}

#[cfg(windows)]
impl Marks {
    pub fn pending(&self) -> bool {
        self.probes.iter().any(|probe| probe.handle != 0)
    }

    pub fn free_slots(&self) -> usize {
        self.probes.iter().filter(|probe| probe.handle == 0).count()
    }

    pub fn floor(&mut self, api: &Api, impact: &Impact, spray: &Spray, scale: f32, life: f32) {
        let [lo, hi] = impact.hit.ped;
        let Some(height) = api.scalar(HEIGHT, &[lo, hi, 0]).map(f32::from_bits) else {
            return;
        };
        for i in 0..impact.layers {
            let Some(args) = drop_mark(impact, height, scale, spray, i, impact.layers, life) else {
                break;
            };
            api.invoke(DECAL, &args);
            api.log_once(&mut self.logged_floor, c"Bloodline VI: floor drops requested");
        }
    }

    pub fn start(
        &mut self,
        api: &Api,
        impact: &Impact,
        spray: &Spray,
        settings: crate::menu::Settings,
    ) {
        let Some(center) = spray.probe(settings.scale()) else {
            return;
        };
        let slots = self.probes.iter_mut().filter(|p| p.handle == 0);
        for (slot, mut probe) in slots
            .zip(center.fan(settings.wall_range()).map(|p| Probe { life: settings.life(), ..p }))
            .take(impact.rays)
        {
            let handle = api
                .scalar(PROBE, &probe.args(impact.hit.ped))
                .unwrap_or_default();
            if handle == 0 || handle == u32::MAX {
                api.log_once(
                    &mut self.logged_failed_probe,
                    c"Bloodline VI: wall probe unavailable",
                );
                break;
            }
            api.log_once(&mut self.logged_probe, c"Bloodline VI: wall probe started");
            probe.handle = handle;
            *slot = probe;
        }
    }

    pub fn poll(&mut self, api: &Api, enabled: bool) {
        for probe in self.probes.iter_mut().filter(|p| p.handle != 0) {
            let mut hit = OutVector::default();
            let mut point = OutVector::EMPTY;
            let mut normal = OutVector::EMPTY;
            let mut entity = OutVector::default();
            let status = api.scalar(
                RESULT,
                &[
                    probe.handle as u64,
                    &raw mut hit as u64,
                    &raw mut point as u64,
                    &raw mut normal as u64,
                    &raw mut entity as u64,
                    0,
                ],
            );
            if !probe.completed(status, enabled) {
                if enabled && probe.handle == 0 {
                    if status == Some(1) {
                        api.log_once(&mut self.expired, c"Bloodline VI: wall probe timed out");
                    } else {
                        api.log_once(&mut self.invalid, c"Bloodline VI: invalid wall probe result");
                    }
                }
                continue;
            }
            if hit.0[0] as u32 == 0 {
                api.log_once(&mut self.missed, c"Bloodline VI: wall probe found no surface");
                continue;
            }
            api.log_once(
                &mut self.logged_hit,
                if entity.0[..2] == [0, 0] {
                    c"Bloodline VI: first probe hit world geometry"
                } else {
                    c"Bloodline VI: first probe hit an entity, skipped"
                },
            );
            if entity.0[..2] != [0, 0] {
                continue;
            }
            if let Some(args) = probe.wall(point, normal) {
                let id = api.scalar(DECAL, &args).unwrap_or_default();
                if id != 0 && id != u32::MAX {
                    api.log_once(
                        &mut self.logged_wall,
                        c"Bloodline VI: wall decal handle returned",
                    );
                } else {
                    api.log_once(
                        &mut self.logged_rejection,
                        c"Bloodline VI: wall decal returned no handle",
                    );
                }
            } else {
                api.log_once(
                    &mut self.skipped,
                    c"Bloodline VI: surface outside wall angle or probe path",
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_sit_on_the_floor_and_fly_along_the_shot() {
        let impact = Impact {
            position: pack([2., 2., 3.]),
            ..Impact::default()
        };
        for side in [-1., 1.] {
            let origin = pack([2., 2., 3.6]);
            let mut spray = Spray::new(origin, Some(pack([2. - side * 4., 2., 4.])), 7);
            spray.shape(1., None);
            assert!(drop_mark(&impact, 1., 1., &spray, 8, 8, 60.).is_none());
            for height in [-1., 3., f32::INFINITY, f32::NAN] {
                assert!(drop_mark(&impact, height, 1., &spray, 0, 8, 60.).is_none());
            }
            let mut ahead = 0;
            let mut farthest = 0f32;
            for i in 0..16 {
                let args = drop_mark(&impact, 1., 1., &spray, i, 16, 60.).unwrap();
                assert_eq!(args[0], hash("blood"));
                let [x, y, z] = unpack([args[1], args[2]]);
                assert!((z - 2.02).abs() < 1e-5);
                assert!((y - 2.).abs() < 1.2);
                if (x - 2.) * side > 0. {
                    ahead += 1;
                }
                farthest = farthest.max((x - 2.) * side);
                let size = f32::from_bits(args[7] as u32);
                assert!((0.04..=0.5).contains(&size));
                assert_eq!(f32::from_bits(args[13] as u32), 60.);
                assert_eq!(unpack([args[5], args[6]]), [0., 0., -1.]);
            }
            assert!(ahead >= 12, "{ahead}");
            assert!(farthest > 1.0 && farthest < 2.5, "{farthest}");
        }
    }

    #[test]
    fn far_drops_are_smaller_than_near_ones() {
        let impact = Impact { position: pack([0., 0., 1.]), ..Impact::default() };
        let spray = Spray::new(pack([0., 0., 1.]), Some(pack([-5., 0., 1.])), 3);
        let size = |i| f32::from_bits(drop_mark(&impact, 1., 1., &spray, i, 12, 45.).unwrap()[7] as u32);
        assert!(size(0) > size(11));
    }

    #[test]
    fn wall_spray_checks_each_ray_against_its_own_geometry() {
        let [main, left, right, ..] = Probe::new([2., 2., 1.], [1., 2., 1.], 2.).unwrap().fan(5.);
        assert!(left.delta[1] < 0. && right.delta[1] > 0.);
        assert!(left.scale < main.scale && right.scale < left.scale);
        let p = OutVector([bits(4.4), bits(1.4), bits(1.2), 0]);
        let n = OutVector([bits(-1.), 0, 0, 0]);
        assert!(left.wall(p, n).is_some());
        assert!(main.wall(p, n).is_none());
        assert!(right.wall(p, n).is_none());
    }

    #[test]
    fn wall_variants_stay_inside_the_selected_horizontal_radius() {
        for reach in [3., 5., 8.] {
            let rays = Probe::new([4., 3., 1.], [1., 1., 1.], 1.)
                .unwrap()
                .fan(reach);
            for ray in rays {
                let [x, y, _] = ray.delta;
                let d = x * x + y * y;
                assert!(d <= reach * reach + 0.001 && d >= 0.95 * reach * reach);
            }
        }
        assert!(size_of::<OutVector>() >= 16);
        assert_eq!(align_of::<OutVector>(), 16);
    }

    #[test]
    fn wall_range_is_independent_of_heading() {
        for view in [[1., 1., 1.], [1., 5., 1.], [1., 3., 1.]] {
            let [x, y, _] = Probe::new([5., 5., 1.], view, 2.).unwrap().delta;
            assert!((x * x + y * y - 25.).abs() < 0.02);
        }
    }

    #[test]
    fn only_actual_vertical_hits_on_the_segment_get_decals() {
        let probe = Probe::new([2., 3., 4.], [-5., 3., 4.], 2.).unwrap();
        assert_eq!(&probe.args([4, 7])[4..], &[1, 4, 7, 7]);
        assert_eq!((probe.age, probe.handle), (0, 0));
        let packed = |p| {
            let [a, b] = pack(p);
            let mut out = OutVector::EMPTY;
            out.0[..2].copy_from_slice(&[a, b]);
            out
        };
        let padded = |[x, y, z]: Point| OutVector([bits(x), bits(y), bits(z), 0]);
        assert!(
            probe
                .wall(packed([3., 3., 4.]), padded([-1., 0., 0.]))
                .is_none()
        );
        for convert in [packed as fn(Point) -> OutVector, padded] {
            let p = convert([3., 3., 4.]);
            let n = convert([-1., 0., 0.]);
            let mark = probe.wall(p, n).unwrap();
            assert_eq!(mark[0], hash("blood"));
            assert_eq!(unpack([mark[1], mark[2]]), [3., 3., 4.]);
            for bad in [[0., 0., 1.], [1., 0., 0.], [0., 0., 0.], [f32::NAN, 0., 0.]] {
                assert!(probe.wall(p, convert(bad)).is_none());
            }
            for bad in [[1., 3., 4.], [8., 3., 4.], [3., 5., 4.]] {
                assert!(probe.wall(convert(bad), n).is_none());
            }
        }
    }

    #[test]
    fn stalled_probes_release_slots_and_stale_hits_are_not_drawn() {
        let fresh = Probe {
            handle: 10,
            ..Probe::default()
        };
        let mut probe = fresh;
        for _ in 0..8 {
            assert!(!probe.completed(Some(1), true));
        }
        assert_eq!(probe.handle, 0);
        probe = fresh;
        for _ in 0..4 {
            assert!(!probe.completed(Some(1), true));
        }
        assert!(probe.completed(Some(2), true));
        probe = fresh;
        assert!(!probe.completed(Some(2), false));
        probe = fresh;
        assert!(probe.completed(Some(2), true));
        assert_eq!(probe.handle, 0);
    }
}
