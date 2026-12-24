// SPDX-License-Identifier: GPL-3.0-or-later
#![cfg_attr(not(test), no_std)]

use core::ffi::{c_char, c_void};

mod aftermath;
mod config;
mod injury;
mod menu;
mod surfaces;
mod trail;

#[cfg(windows)]
const LIMIT: usize = 128;
#[cfg(windows)]
const BUILD: u32 = 1794606036;
type Ped = [u64; 2];

#[repr(C)]
struct Header {
    size: u32,
    major: u16,
    minor: u16,
}

#[repr(C)]
struct Api {
    header: Header,
    log: extern "C" fn(*const c_char),
    game_name: *const c_void,
    build: extern "C" fn() -> u32,
    blocked: extern "C" fn() -> i32,
    register: extern "C" fn(*mut c_void, extern "C" fn(*mut c_void), *mut c_void) -> i32,
    unregister: *const c_void,
    wait: extern "C" fn(u32),
    init: extern "C" fn(u64),
    push: extern "C" fn(u64),
    call: extern "C" fn() -> *const u64,
    global: *const c_void,
    keyboard: extern "C" fn(extern "C" fn(u32, i32, *mut c_void), *mut c_void) -> i32,
    tick: *const c_void,
    world: extern "C" fn(u32, *mut Ped, i32) -> i32,
    unused_since_1_2: [*const c_void; 4],
    exists: extern "C" fn(u64) -> i32,
    unused_since_1_5: [*const c_void; 12],
    block_input: extern "C" fn(u32) -> i32,
    notify: extern "C" fn(*const c_char, i32) -> i32,
}

const fn hash(name: &str) -> u64 {
    let mut h = 0u32;
    let mut i = 0;
    while i < name.len() {
        h = h.wrapping_add(name.as_bytes()[i].to_ascii_lowercase() as u32);
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
        i += 1;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15) as u64
}

macro_rules! native {
    ($name:literal) => {
        0x5649_0000_0000_0000 | hash($name)
    };
}

const HEALTH: u64 = native!("GET_ENTITY_HEALTH");
const HUMAN: u64 = native!("IS_PED_HUMAN");
const PLAYER: u64 = native!("IS_PED_A_PLAYER");
const COORDS: u64 = native!("GET_ENTITY_COORDS");
const CAMERA: u64 = native!("GET_FINAL_RENDERED_CAM_COORD");
const LAST_BONE: u64 = native!("GET_PED_LAST_DAMAGE_BONE");
const BONE_POS: u64 = native!("GET_PED_BONE_COORDS");
const HEIGHT: u64 = native!("GET_ENTITY_HEIGHT_ABOVE_GROUND");
const FALLING: u64 = native!("IS_PED_FALLING");
const SOURCE: u64 = native!("GET_PED_SOURCE_OF_DEATH");
const EXISTS: u64 = native!("DOES_ENTITY_EXIST");
const FLOOR: u64 = native!("_ADD_BLOOD_POOL_2");
const PROBE: u64 = native!("START_SHAPE_TEST_LOS_PROBE");
const RESULT: u64 = native!("GET_SHAPE_TEST_RESULT");
const DECAL: u64 = native!("_0xDB107A3FA834D989");
const POOL: u64 = native!("_ADD_BLOOD_POOLS_FOR_PED");
const GROUP: u64 = native!("GET_WEAPONTYPE_GROUP");
const LOCO: u64 = native!("_FAKE_SET_PED_LOCO_INJURED");
const MISSION: u64 = native!("IS_ENTITY_A_MISSION_ENTITY");
const ON_FOOT: u64 = native!("IS_PED_ON_FOOT");
const TIMER: u64 = native!("GET_GAME_TIMER");
const PACK: u64 = native!("APPLY_PED_DAMAGE_PACK");
const SET_MISSION: u64 = native!("SET_ENTITY_AS_MISSION_ENTITY");
const RELEASE: u64 = native!("SET_PED_AS_NO_LONGER_NEEDED");
const GAIT: [u64; 4] = [LOCO, MISSION, ON_FOOT, TIMER];
const REQUIRED: [u64; 3] = [HEALTH, HUMAN, PLAYER];
const WALLS: [u64; 4] = [CAMERA, PROBE, RESULT, DECAL];

#[derive(Clone, Copy, Default)]
struct Sample {
    ped: Ped,
    health: i32,
}

fn last_health(previous: &[Sample], index: usize, ped: Ped) -> Option<i32> {
    previous
        .get(index)
        .filter(|old| old.ped == ped)
        .or_else(|| previous.iter().find(|old| old.ped == ped))
        .map(|old| old.health)
}

fn sample(
    previous: &[Sample],
    index: usize,
    ped: Ped,
    tick: u32,
    read: impl FnOnce() -> Option<u32>,
) -> (Sample, bool) {
    if ped == [0, 0] {
        return (Sample::default(), false);
    }
    let old = last_health(previous, index, ped);
    let phase = (ped[0] ^ ped[1]).wrapping_mul(0x9e3779b97f4a7c15) >> 61;
    if old == Some(0) && tick & 7 != phase as u32 {
        return (Sample { ped, health: 0 }, false);
    }
    let Some(value) = read() else {
        return (Sample::default(), false);
    };
    let health = (value as i32).max(0);
    (Sample { ped, health }, old.is_some_and(|hp| health < hp))
}

fn unpack([xy, z]: [u64; 2]) -> [f32; 3] {
    [xy as u32, (xy >> 32) as u32, z as u32].map(f32::from_bits)
}

fn valid_position(position: [u64; 2]) -> bool {
    let values = unpack(position);
    values != [0.0; 3] && values.iter().all(|v| v.abs() < 100_000.0)
}

fn distance_squared(hit: [u64; 2], camera: Option<[u64; 2]>) -> f32 {
    let Some(camera) = camera else { return 0.0 };
    let [x, y, z] = unpack(hit);
    let [cx, cy, cz] = unpack(camera);
    (x - cx) * (x - cx) + (y - cy) * (y - cy) + (z - cz) * (z - cz)
}

fn detail(d2: f32) -> u32 {
    if d2 > 100.0 * 100.0 {
        0
    } else if d2 > 50.0 * 50.0 {
        1
    } else if d2 > 25.0 * 25.0 {
        2
    } else {
        3
    }
}

#[derive(Clone, Copy, Default)]
struct Impact {
    hit: Sample,
    position: [u64; 2],
    distance: f32,
    pool: bool,
    gait_bone: Option<u32>,
    layers: usize,
    rays: usize,
    trail: bool,
}

struct Impacts {
    slots: [Impact; 8],
    free_probes: usize,
    limit: usize,
    len: usize,
}

impl Impacts {
    fn new(settings: menu::Settings, free_probes: usize) -> Self {
        Self {
            free_probes,
            slots: [Impact::default(); 8],
            limit: 1 << settings.limit,
            len: 0,
        }
    }

    fn push(&mut self, mut impact: Impact) {
        if self.free_probes == 0 {
            impact.rays = 0;
        }
        if impact.layers == 0
            && impact.rays == 0
            && !impact.trail
            && !impact.pool
            && !impact.gait_bone.is_some_and(injury::leg)
        {
            return;
        }
        for slot in &mut self.slots[..self.len] {
            if impact.distance < slot.distance {
                core::mem::swap(slot, &mut impact);
            }
        }
        if self.len < self.limit {
            self.slots[self.len] = impact;
            self.len += 1;
        }
    }

    fn allocate(&mut self) -> &[Impact] {
        let hits = &mut self.slots[..self.len];
        let mut probes = self.free_probes;
        let mut reserve = hits.iter().filter(|h| h.rays > 0).count();
        for hit in hits.iter_mut().filter(|h| h.rays > 0) {
            reserve -= 1;
            hit.rays = hit
                .rays
                .min(probes.saturating_sub(reserve).max(1))
                .min(probes);
            probes -= hit.rays;
        }
        let mut extra = 32 - hits.iter().map(|h| h.layers.min(2)).sum::<usize>();
        for hit in hits.iter_mut().filter(|h| h.layers > 0) {
            hit.layers = hit.layers.min(2 + extra);
            extra -= hit.layers.saturating_sub(2);
        }
        hits
    }
}

#[cfg(windows)]
impl Api {
    fn log_once(&self, reported: &mut bool, message: &core::ffi::CStr) {
        if !*reported {
            (self.log)(message.as_ptr());
            *reported = true;
        }
    }

    fn human_npc(&self, ped: Ped) -> Option<bool> {
        Some(self.flag(HUMAN, &ped)? && !self.flag(PLAYER, &ped)?)
    }

    fn invoke(&self, native: u64, args: &[u64]) -> *const u64 {
        (self.init)(native);
        for &arg in args {
            (self.push)(arg);
        }
        (self.call)()
    }

    fn scalar(&self, native: u64, args: &[u64]) -> Option<u32> {
        unsafe { self.invoke(native, args).as_ref().map(|v| *v as u32) }
    }

    fn flag(&self, native: u64, args: &[u64]) -> Option<bool> {
        self.scalar(native, args).map(|value| value as u8 != 0)
    }

    fn pair(&self, native: u64, args: &[u64]) -> Option<[u64; 2]> {
        let ptr = self.invoke(native, args).cast::<[u64; 2]>();
        unsafe { ptr.as_ref().copied() }
    }

    fn position(&self, native: u64, args: &[u64]) -> Option<[u64; 2]> {
        self.pair(native, args).filter(|&p| valid_position(p))
    }

    fn source_position(&self, hit: Sample) -> Option<[u64; 2]> {
        let source = self.pair(SOURCE, &hit.ped)?;
        if source == [0, 0] || source == hit.ped || self.flag(EXISTS, &source) != Some(true) {
            return None;
        }
        self.position(COORDS, &[source[0], source[1], 0])
    }

    fn last_bone(&self, [lo, hi]: Ped) -> Option<u32> {
        let mut bone = 0u64;
        let out = core::ptr::addr_of_mut!(bone) as u64;
        (self.flag(LAST_BONE, &[lo, hi, out]) == Some(true) && bone as u32 != 0)
            .then_some(bone as u32)
    }
}

#[cfg(windows)]
unsafe extern "C" {
    fn register_limbs(profile: *const u8, len: usize, level: u32) -> i32;
    fn bloodline_gore_update(level: u32, bullets: f32, boom: f32, range: f32, chance: f32);
}

#[cfg(windows)]
pub fn gore_update(settings: menu::Settings) {
    unsafe {
        bloodline_gore_update(
            settings.level(),
            settings.bullet_factor() as f32,
            settings.boom_factor() as f32,
            settings.boom_range(),
            settings.boom_chance(),
        )
    }
}

#[cfg(windows)]
extern "C" fn script(user: *mut c_void) {
    let api = unsafe { &*user.cast::<Api>() };
    let mut settings = config::load();
    static mut PROFILE: [u8; 768] = [0; 768];
    let profile = unsafe { &mut *&raw mut PROFILE };
    let len = config::profile_text(settings, profile);
    if unsafe { register_limbs(profile.as_ptr(), len, settings.level()) } != 0 {
        (api.log)(c"Bloodline VI: limb registration failed".as_ptr());
        return;
    }
    let mut menu = menu::Menu::default();
    menu::Menu::register(api, settings.lang);
    let available = |id| (api.exists)(id) != 0;
    let base = REQUIRED.into_iter().all(available);
    let walls = base && WALLS.into_iter().all(available);
    let floor = base && available(FLOOR) && available(HEIGHT);
    let pools = base && available(POOL);
    let bones = available(LAST_BONE);
    let bone_pos = available(BONE_POS);
    let coordinates = available(COORDS);
    let camera = available(CAMERA);
    let gait_available = base
        && bones
        && coordinates
        && camera
        && available(EXISTS)
        && GAIT.into_iter().all(available);
    let mut injuries = injury::Injuries::default();
    if !gait_available {
        (api.log)(c"Bloodline VI: injury movement unavailable".as_ptr());
    }
    let falling = available(FALLING);
    let source = available(SOURCE) && available(EXISTS);
    if !floor || !pools || !walls || !available(GROUP) {
        (api.log)(c"Bloodline VI: missing native, check shvi/natives/1794606036.json".as_ptr());
    } else {
        (api.log)(c"Bloodline VI: floor, wall and hit group natives ready".as_ptr());
    }
    static mut PEDS: [Ped; LIMIT] = [[0; 2]; LIMIT];
    static mut HISTORY: [Sample; LIMIT * 2] = [Sample {
        ped: [0; 2],
        health: 0,
    }; LIMIT * 2];
    let buffers = (&raw mut PEDS, &raw mut HISTORY);
    let (peds, history) = unsafe { (&mut *buffers.0, &mut *buffers.1) };
    let (mut current, mut previous) = history.split_at_mut(LIMIT);
    let mut previous_len = 0;
    let mut missed_scan = false;
    let mut tick = 0u32;
    let mut marks = surfaces::Marks::default();
    let mut trails = trail::Trails::default();
    let trail_available = floor
        && camera
        && coordinates
        && available(EXISTS)
        && available(ON_FOOT)
        && available(TIMER);
    let timer = available(TIMER);
    let clothes_available = base && available(PACK);
    let growth_available = floor && coordinates && timer;
    let corpses_available = base
        && timer
        && available(EXISTS)
        && available(MISSION)
        && available(SET_MISSION)
        && available(RELEASE);
    static mut AFTERMATH: aftermath::Aftermath = unsafe { core::mem::zeroed() };
    let aftermath = unsafe { &mut *&raw mut AFTERMATH };
    let mut unsupported = false;
    while (api.blocked)() == 0 {
        let selected = menu.draft.unwrap_or(settings);
        menu.effects_unavailable = unsupported
            || (selected.gait > 0 && !gait_available)
            || (selected.trail && !trail_available)
            || ((!walls || !coordinates) && (selected.walls > 0 || selected.drops > 0))
            || (!pools && selected.pool_growth_ms() == Some(0))
            || (!growth_available && selected.pool_growth_ms().is_some_and(|d| d > 0))
            || (!clothes_available && selected.clothes)
            || (!corpses_available && selected.max_bodies() > 0);
        menu.poll(api, &mut settings);
        let gait = settings.gait > 0 && gait_available && !unsupported;
        injuries.poll(api, if gait { settings.gait_ms() } else { 0 });
        if marks.pending() {
            marks.poll(api, menu.draft.is_none() && settings.walls > 0);
        }
        if menu.draft.is_some() {
            (api.wait)(0);
            previous_len = 0;
            continue;
        }
        let draw_floor = coordinates && walls && settings.drops > 0;
        let draw_walls = coordinates && walls && settings.walls > 0;
        let surfaces = draw_floor || draw_walls;
        let track_trails = settings.trail && trail_available && !unsupported;
        let mut trail_time = None;
        if trails.pending() {
            if track_trails {
                trail_time = api.scalar(TIMER, &[]);
                if let Some(now) = trail_time {
                    trails.poll(api, now, settings.scale(), settings.life());
                }
            } else {
                trails = trail::Trails::default();
            }
        }
        let want_pool = pools && settings.pool_growth_ms() == Some(0);
        let want_growth = growth_available && settings.pool_growth_ms().is_some_and(|d| d > 0);
        let want_clothes = clothes_available && settings.clothes;
        let want_corpses = corpses_available && settings.max_bodies() > 0;
        if aftermath.pending()
            && let Some(now) = api.scalar(TIMER, &[])
        {
            aftermath.poll(api, now, settings);
        }
        let extras = want_growth || want_clothes || want_corpses;
        if unsupported || (!surfaces && !want_pool && !gait && !track_trails && !extras) {
            previous_len = 0;
            (api.wait)(75);
            continue;
        }
        let count = (api.world)(0, peds.as_mut_ptr(), LIMIT as i32);
        if count == -4 {
            (api.log)(c"Bloodline VI: ped pool unsupported".as_ptr());
            unsupported = true;
            continue;
        }
        if count < 0 {
            if missed_scan {
                previous_len = 0;
            }
            missed_scan = true;
            (api.wait)(75);
            continue;
        }
        missed_scan = false;
        tick = tick.wrapping_add(1);
        let count = (count as usize).min(LIMIT);
        let free_probes = marks.free_slots();
        let mut impacts = Impacts::new(settings, free_probes);
        let mut eye = None;
        for (i, &ped) in peds[..count].iter().enumerate() {
            let (hit, damaged) = sample(&previous[..previous_len], i, ped, tick, || {
                api.scalar(HEALTH, &ped)
            });
            current[i] = hit;
            let pool = want_pool && hit.health == 0;
            let living = (gait || track_trails) && hit.health > 0;
            if !damaged
                || (!surfaces && !pool && !living && !extras)
                || api.human_npc(ped) != Some(true)
            {
                continue;
            }
            if hit.health == 0 && (want_growth || want_corpses) {
                if let Some(now) = api.scalar(TIMER, &[]) {
                    if want_growth {
                        aftermath.died(ped, now);
                    }
                    if want_corpses {
                        aftermath.keep(api, ped, now, settings.max_bodies());
                    }
                }
            }
            if want_clothes {
                let bone = if bones { api.last_bone(ped) } else { None };
                aftermath.clothes(api, ped, bone, hit.health == 0);
            }
            let mut impact = Impact {
                hit,
                pool,
                distance: f32::MAX,
                ..Impact::default()
            };
            let position = if coordinates {
                api.position(COORDS, &[ped[0], ped[1], 0])
            } else {
                None
            };
            if let Some(position) = position {
                let view = *eye.get_or_insert_with(|| {
                    if camera {
                        api.position(CAMERA, &[])
                    } else {
                        None
                    }
                });
                impact.position = position;
                impact.distance = distance_squared(position, view);
                if living && view.is_some() && impact.distance <= 50.0 * 50.0 {
                    if gait {
                        impact.gait_bone = api.last_bone(ped);
                    }
                    impact.trail = track_trails && impact.distance <= 25.0 * 25.0;
                }
                let quality = detail(impact.distance);
                if quality == 0 {
                    continue;
                }
                if draw_floor {
                    impact.layers = [0, 4, 8, 12, 16]
                        [settings.drops.min(if quality == 3 { 4 } else { quality }) as usize];
                }
                if draw_walls
                    && free_probes > 0
                    && quality >= 2
                    && (view.is_some() || (source && hit.health == 0))
                    && (!falling || api.flag(FALLING, &ped) == Some(false))
                {
                    impact.rays = [0, 1, 3, 5][settings.walls.min(quality) as usize];
                }
            }
            impacts.push(impact);
        }
        for impact in impacts.allocate() {
            let ped = impact.hit.ped;
            if impact.trail
                && let Some(now) = trail_time.or_else(|| api.scalar(TIMER, &[]))
            {
                trail_time = Some(now);
                trails.hit(ped, impact.position, now);
            }
            let spatter = impact.layers > 0 || impact.rays > 0;
            let bone = if let Some(id) = impact.gait_bone {
                injuries.hit(api, ped, id);
                Some(id)
            } else if bones && spatter && bone_pos {
                api.last_bone(ped)
            } else {
                None
            };
            if impact.pool {
                api.invoke(POOL, &impact.hit.ped);
            }
            if spatter {
                let origin = bone
                    .filter(|_| bone_pos)
                    .and_then(|id| api.position(BONE_POS, &[ped[0], ped[1], id as u64, 0, 0]))
                    .filter(|&p| distance_squared(p, Some(impact.position)) < 4.0)
                    .unwrap_or(impact.position);
                let view = eye.flatten();
                let from = if source && impact.hit.health == 0 {
                    api.source_position(impact.hit).or(view)
                } else {
                    view
                };
                let mut spray = surfaces::Spray::new(origin, from, tick ^ ped[0] as u32);
                if impact.layers > 0 {
                    spray.shape(settings.spread_factor(), bone);
                    marks.floor(api, impact, &spray, settings.scale(), settings.life());
                }
                if impact.rays > 0 && from.is_some() {
                    marks.start(api, impact, &spray, settings);
                }
            }
        }
        previous_len = count;
        core::mem::swap(&mut current, &mut previous);
        let mut delay = 75;
        if marks.pending()
            && available(TIMER)
            && let Some(start) = api.scalar(TIMER, &[])
        {
            (api.wait)(0);
            if (api.blocked)() != 0 {
                break;
            }
            if let Some(now) = api.scalar(TIMER, &[]) {
                delay = 75u32.saturating_sub(now.wrapping_sub(start));
            }
            if delay != 0 {
                marks.poll(api, true);
            }
        }
        if delay != 0 {
            (api.wait)(delay);
        }
    }
}

#[cfg(windows)]
#[unsafe(no_mangle)]
unsafe extern "C" fn bloodline_start(ptr: *const Header, owner: *mut c_void) -> i32 {
    let Some(header) = (unsafe { ptr.as_ref() }) else {
        return -5;
    };
    if header.major != 1 || (header.size as usize) < size_of::<Api>() {
        return -5;
    }
    let api = unsafe { &*ptr.cast::<Api>() };
    if (api.blocked)() != 0 {
        return -3;
    }
    if (api.build)() != BUILD {
        return -4;
    }
    if let Some(message) = config::legacy_plugin_present() {
        (api.log)(message.as_ptr());
        return -1;
    }
    (api.register)(owner, script, ptr.cast_mut().cast())
}

#[cfg(not(test))]
#[unsafe(no_mangle)]
static _fltused: i32 = 0;

#[cfg(not(test))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    unsafe { core::arch::asm!("ud2", options(noreturn)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_layout_and_asset_keys() {
        assert_eq!(core::mem::offset_of!(Api, world), 112);
        assert_eq!(core::mem::offset_of!(Api, exists), 152);
        assert_eq!(core::mem::offset_of!(Api, keyboard), 96);
        assert_eq!(core::mem::offset_of!(Api, block_input), 256);
        assert_eq!(core::mem::offset_of!(Api, notify), 264);
        assert_eq!(size_of::<Api>(), 272);
        assert_eq!(hash("blood"), 0xca1d58f8);
        let keys = [
            REQUIRED.as_slice(),
            WALLS.as_slice(),
            GAIT.as_slice(),
            &[
                GROUP, COORDS, HEIGHT, FLOOR, LAST_BONE, BONE_POS, FALLING, SOURCE, EXISTS, PACK,
                SET_MISSION, RELEASE,
            ],
        ]
        .concat();
        for (i, id) in keys.iter().enumerate() {
            assert_eq!(id >> 48, 0x5649);
            assert!(!keys[..i].contains(id));
            assert_ne!(*id, POOL);
        }
    }

    #[test]
    fn damage_follows_both_reference_words_across_reordering() {
        let damaged = |previous: &[Sample], hit: Sample| {
            sample(previous, 0, hit.ped, 0, || Some(hit.health as u32)).1
        };
        let a = Sample {
            ped: [3, 5],
            health: 80,
        };
        let b = Sample {
            ped: [3, 6],
            health: 20,
        };
        let death = Sample { health: 0, ..a };
        assert!(!damaged(&[], a));
        assert!(!damaged(&[a], b));
        assert!(!damaged(&[a, b], b));
        assert!(damaged(&[b, a], Sample { health: 70, ..a }));
        assert!(damaged(&[a], death));
        assert!(!damaged(&[death], death));
        assert!(!damaged(&[death], a));
    }

    #[test]
    fn dead_peds_get_one_recheck_in_eight_scans_and_living_peds_never_skip() {
        let mut previous = [Sample::default(); 128];
        for (i, s) in previous.iter_mut().enumerate() {
            s.ped = [i as u64 + 1, 123];
        }
        for health in [0, 100] {
            let mut reads = 0;
            for s in &mut previous {
                s.health = health;
            }
            for tick in 0..8 {
                for (i, s) in previous.iter().enumerate() {
                    let (next, damaged) = sample(&previous, i, s.ped, tick, || {
                        reads += 1;
                        Some(health as u32)
                    });
                    assert!(!damaged);
                    assert_eq!((next.ped, next.health), (s.ped, health));
                }
            }
            assert_eq!(reads, if health == 0 { 128 } else { 1024 });
        }
        assert_eq!(
            sample(&previous, 0, previous[0].ped, 1, || None).0.ped,
            [0, 0]
        );
    }

    #[test]
    fn full_detail_nearby_and_when_camera_missing() {
        let pos = |z: f32| [1.0f32.to_bits() as u64, z.to_bits() as u64];
        assert_eq!(detail(distance_squared(pos(200.), None)), 3);
        assert_eq!(
            [0., 25., 26., 50., 51., 100., 101.]
                .map(|z| detail(distance_squared(pos(z), Some(pos(0.))))),
            [3, 3, 2, 2, 1, 1, 0]
        );
    }

    #[test]
    fn budget_keeps_base_layers_for_all_targets() {
        for limit in 0..=3 {
            let mut impacts = Impacts::new(
                menu::Settings {
                    limit,
                    ..menu::Settings::default()
                },
                8,
            );
            impacts.push(Impact {
                pool: true,
                distance: 12000.,
                ..Impact::default()
            });
            for i in (0..8).rev() {
                impacts.push(Impact {
                    hit: Sample {
                        ped: [i, 1],
                        health: 32,
                    },
                    position: [1, i],
                    distance: i as f32,
                    layers: 8,
                    ..Impact::default()
                });
            }
            let hits = impacts.allocate();
            assert_eq!(hits.len(), 1 << limit);
            assert_eq!(hits[0].layers, 8);
            for (i, h) in hits.iter().enumerate() {
                assert_eq!(h.hit.ped, [i as u64, 1]);
                assert_eq!(h.position, [1, i as u64]);
                assert_eq!(h.distance, i as f32);
                assert!((2..=8).contains(&h.layers));
            }
            let total = hits.iter().map(|h| h.layers).sum::<usize>();
            assert_eq!(total, (8 << limit).min(32));
        }
    }

    #[test]
    fn full_probe_queue_does_not_displace_a_pool() {
        let mut impacts = Impacts::new(
            menu::Settings {
                limit: 0,
                ..menu::Settings::default()
            },
            0,
        );
        impacts.push(Impact {
            rays: 5,
            ..Impact::default()
        });
        impacts.push(Impact {
            pool: true,
            distance: 25.,
            ..Impact::default()
        });
        assert!(impacts.allocate()[0].pool);
    }

    #[test]
    fn non_leg_hit_does_not_use_a_slot_when_spatter_is_off() {
        let mut impacts = Impacts::new(
            menu::Settings {
                limit: 0,
                ..menu::Settings::default()
            },
            8,
        );
        impacts.push(Impact {
            gait_bone: Some(hash("skel_l_hand") as u32),
            ..Impact::default()
        });
        impacts.push(Impact {
            distance: 25.,
            pool: true,
            ..Impact::default()
        });
        assert!(impacts.allocate()[0].pool);
    }

    #[test]
    fn only_visible_marks_reserve_layers() {
        let mut impacts = Impacts::new(
            menu::Settings {
                limit: 3,
                ..menu::Settings::default()
            },
            8,
        );
        impacts.push(Impact::default());
        impacts.push(Impact {
            pool: true,
            distance: f32::MAX,
            ..Impact::default()
        });
        for _ in 0..3 {
            impacts.push(Impact {
                layers: 8,
                ..Impact::default()
            });
        }
        let hits = impacts.allocate();
        assert_eq!(
            hits.iter().map(|h| h.layers).collect::<Vec<_>>(),
            [8, 8, 8, 0]
        );
        assert!(hits[3].pool);
    }

    #[test]
    fn maximum_spatter_keeps_both_effect_budgets_independent() {
        for count in 1..=8 {
            for free in 0..=8 {
                let mut impacts = Impacts::new(
                    menu::Settings {
                        limit: 3,
                        ..menu::Settings::default()
                    },
                    free,
                );
                for i in 0..count {
                    impacts.push(Impact {
                        distance: i as f32,
                        layers: 12,
                        rays: 5,
                        ..Impact::default()
                    });
                }
                let hits = impacts.allocate();
                assert_eq!(
                    hits.iter().map(|h| h.layers).sum::<usize>(),
                    (12 * count).min(32)
                );
                assert_eq!(
                    hits.iter().map(|h| h.rays).sum::<usize>(),
                    (5 * count).min(free)
                );
                assert!(
                    hits.iter()
                        .all(|h| h.layers >= 2 && h.layers <= 12 && h.rays <= 5)
                );
            }
        }
    }

    #[test]
    fn wall_only_hits_reserve_one_ray_per_nearby_target_first() {
        for free in 0..=8 {
            let mut impacts = Impacts::new(menu::Settings::default(), free);
            for d in (1..=4).rev() {
                impacts.push(Impact {
                    distance: d as f32,
                    rays: 5,
                    ..Impact::default()
                });
            }
            let hits = impacts.allocate();
            assert_eq!(hits.len(), if free == 0 { 0 } else { 4 });
            assert_eq!(hits.iter().map(|h| h.rays).sum::<usize>(), free);
            for (i, hit) in hits.iter().enumerate() {
                assert_eq!(hit.distance, (i + 1) as f32);
                assert_eq!(hit.rays > 0, i < free);
                assert_eq!(hit.layers, 0);
            }
        }
    }

    #[test]
    fn no_origin_or_invalid_coordinates() {
        assert!(!valid_position([0, 0]));
        assert!(!valid_position([1, f32::NAN.to_bits() as u64]));
        assert!(!valid_position([(f32::INFINITY.to_bits() as u64) << 32, 0]));
        assert!(valid_position([(-32f32).to_bits() as u64, 0]));
    }
}
