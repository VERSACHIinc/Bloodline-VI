// SPDX-License-Identifier: GPL-3.0-or-later
use crate::surfaces::{bits, pack};
use crate::{Ped, hash, unpack, valid_position};
#[cfg(windows)]
use crate::{Api, COORDS, EXISTS, FLOOR, HEIGHT, MISSION, PACK, RELEASE, SET_MISSION};

const PACK_FACE: u32 = 0x3429_9488;
const PACK_BODY: u32 = 0xECDB_5427;
const PACK_BIG: u32 = 0xD7D6_36E5;

const STEPS: [f32; 5] = [0.45, 0.62, 0.8, 0.98, 1.15];

pub fn head(bone: u32) -> bool {
    ["skel_head", "skel_neck_1", "skel_neck_2"]
        .iter()
        .any(|name| hash(name) as u32 == bone)
}

pub fn clothes_pack(bone: Option<u32>, dead: bool) -> (u32, f32) {
    match bone {
        Some(id) if head(id) => (PACK_FACE, if dead { 0.9 } else { 0.5 }),
        _ if dead => (PACK_BIG, 0.8),
        _ => (PACK_BODY, 0.4),
    }
}

pub fn pool_args(at: [f32; 3], size: f32, lasting: bool) -> [u64; 8] {
    let [xy, z] = pack(at);
    let size = size.clamp(0.3, 2.5);
    [xy, z, bits(size), bits(size), bits(0.), lasting as u64, bits(1.), 0]
}

#[derive(Clone, Copy, Default)]
struct Growth {
    ped: Ped,
    start: u32,
    step: u8,
}

impl Growth {
    fn due(&mut self, now: u32, duration: u32) -> Option<f32> {
        let index = self.step as usize;
        if self.ped == [0, 0] || index >= STEPS.len() {
            self.ped = [0, 0];
            return None;
        }
        let at = duration / (STEPS.len() as u32 - 1) * index as u32;
        if now.wrapping_sub(self.start) < at {
            return None;
        }
        self.step += 1;
        Some(STEPS[index])
    }
}

#[derive(Clone, Copy, Default)]
struct Corpse {
    ped: Ped,
    since: u32,
}

#[derive(Default)]
pub struct Aftermath {
    pools: [Growth; 16],
    corpses: [Corpse; 32],
    last_check: u32,
    #[cfg(windows)]
    logged_pool: bool,
    #[cfg(windows)]
    logged_corpse: bool,
    #[cfg(windows)]
    logged_clothes: bool,
}

impl Aftermath {
    pub fn pending(&self) -> bool {
        self.pools.iter().any(|g| g.ped != [0, 0]) || self.corpses.iter().any(|c| c.ped != [0, 0])
    }

    pub fn died(&mut self, ped: Ped, now: u32) {
        if ped == [0, 0] || self.pools.iter().any(|g| g.ped == ped) {
            return;
        }
        let slot = self
            .pools
            .iter()
            .position(|g| g.ped == [0, 0])
            .unwrap_or_else(|| {
                (0..self.pools.len())
                    .max_by_key(|&i| now.wrapping_sub(self.pools[i].start))
                    .unwrap_or(0)
            });
        self.pools[slot] = Growth {
            ped,
            start: now,
            step: 0,
        };
    }

    fn keep_slot(&self, max: usize, now: u32) -> (usize, Option<Ped>) {
        let used = self.corpses[..max].iter().filter(|c| c.ped != [0, 0]).count();
        if used < max {
            let free = self.corpses[..max].iter().position(|c| c.ped == [0, 0]).unwrap_or(0);
            return (free, None);
        }
        let oldest = (0..max)
            .max_by_key(|&i| now.wrapping_sub(self.corpses[i].since))
            .unwrap_or(0);
        (oldest, Some(self.corpses[oldest].ped))
    }
}

#[cfg(windows)]
impl Aftermath {
    #[inline(never)]
    pub fn clothes(&mut self, api: &Api, ped: Ped, bone: Option<u32>, dead: bool) {
        let (pack, amount) = clothes_pack(bone, dead);
        api.invoke(PACK, &[ped[0], ped[1], pack as u64, bits(amount), bits(1.)]);
        api.log_once(&mut self.logged_clothes, c"Bloodline VI: blood on clothes applied");
    }

    #[inline(never)]
    pub fn keep(&mut self, api: &Api, ped: Ped, now: u32, max: usize) {
        let max = max.min(self.corpses.len());
        if max == 0 || ped == [0, 0] || self.corpses.iter().any(|c| c.ped == ped) {
            return;
        }
        if api.flag(MISSION, &ped) != Some(false) {
            return;
        }
        let (slot, pushed) = self.keep_slot(max, now);
        if let Some(old) = pushed {
            release(api, old);
        }
        api.invoke(SET_MISSION, &[ped[0], ped[1], 0, 1]);
        self.corpses[slot] = Corpse { ped, since: now };
        api.log_once(&mut self.logged_corpse, c"Bloodline VI: keeping corpses");
    }

    #[inline(never)]
    pub fn poll(&mut self, api: &Api, now: u32, settings: crate::menu::Settings) {
        if let Some(duration) = settings.pool_growth_ms().filter(|&d| d > 0) {
            let lasting = settings.keep >= 3;
            for growth in &mut self.pools {
                let Some(step) = growth.due(now, duration) else {
                    continue;
                };
                let ped = growth.ped;
                let Some(position) = api.position(COORDS, &[ped[0], ped[1], 0]) else {
                    growth.ped = [0, 0];
                    continue;
                };
                let Some(height) = api.scalar(HEIGHT, &[ped[0], ped[1], 0]).map(f32::from_bits)
                else {
                    growth.ped = [0, 0];
                    continue;
                };
                if !(0.0..=1.5).contains(&height) || !valid_position(position) {
                    growth.ped = [0, 0];
                    continue;
                }
                let [x, y, z] = unpack(position);
                let args = pool_args([x, y, z - height + 0.02], step * settings.scale(), lasting);
                api.invoke(FLOOR, &args);
                api.log_once(&mut self.logged_pool, c"Bloodline VI: spreading pool step drawn");
            }
        } else {
            self.pools = Default::default();
        }
        if now.wrapping_sub(self.last_check) < 1000 {
            return;
        }
        self.last_check = now;
        let max = settings.max_bodies().min(self.corpses.len());
        let life = (settings.life() * 1000.) as u32;
        for (i, corpse) in self.corpses.iter_mut().enumerate() {
            if corpse.ped == [0, 0] {
                continue;
            }
            if api.flag(EXISTS, &corpse.ped) != Some(true) {
                corpse.ped = [0, 0];
                continue;
            }
            if i >= max || now.wrapping_sub(corpse.since) > life.max(60_000) {
                release(api, corpse.ped);
                corpse.ped = [0, 0];
            }
        }
    }
}

#[cfg(windows)]
fn release(api: &Api, ped: Ped) {
    if ped == [0, 0] || api.flag(EXISTS, &ped) != Some(true) {
        return;
    }
    let mut reference = ped;
    api.invoke(RELEASE, &[core::ptr::addr_of_mut!(reference) as u64]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pool_spreads_in_steps_and_ends() {
        let mut growth = Growth { ped: [1, 2], start: u32::MAX - 10, step: 0 };
        let start = growth.start;
        assert_eq!(growth.due(start, 4000), Some(STEPS[0]));
        assert_eq!(growth.due(start.wrapping_add(500), 4000), None);
        assert_eq!(growth.due(start.wrapping_add(1000), 4000), Some(STEPS[1]));
        for _ in 2..STEPS.len() {
            assert!(growth.due(start.wrapping_add(4000), 4000).is_some());
        }
        assert_eq!(growth.due(start.wrapping_add(9000), 4000), None);
        assert_eq!(growth.ped, [0, 0]);
    }

    #[test]
    fn pool_args_never_tiny() {
        let args = pool_args([1., 2., 3.], 0.05, false);
        assert_eq!(f32::from_bits(args[2] as u32), 0.3);
        assert_eq!(args[2], args[3]);
        assert_eq!(f32::from_bits(args[6] as u32), 1.);
        assert_eq!(pool_args([1., 2., 3.], 1., true)[5], 1);
        assert!(STEPS.iter().all(|&s| s >= 0.4));
    }

    #[test]
    fn died_ignores_repeats_and_replaces_oldest() {
        let mut a = Aftermath::default();
        for i in 0..16 {
            a.died([i + 1, 0], i as u32 * 10);
        }
        a.died([5, 0], 500);
        assert_eq!(a.pools.iter().filter(|g| g.ped == [5, 0]).count(), 1);
        a.died([99, 0], 1000);
        assert!(a.pools.iter().any(|g| g.ped == [99, 0]));
        assert!(!a.pools.iter().any(|g| g.ped == [1, 0]));
        assert!(a.pending());
    }

    #[test]
    fn corpse_limit_pushes_out_the_oldest() {
        let mut a = Aftermath::default();
        for i in 0..8 {
            let (slot, pushed) = a.keep_slot(8, 100 + i as u32);
            assert!(pushed.is_none());
            a.corpses[slot] = Corpse { ped: [i + 1, 0], since: 100 + i as u32 };
        }
        let (slot, pushed) = a.keep_slot(8, 200);
        assert_eq!(pushed, Some([1, 0]));
        assert_eq!(slot, 0);
    }

    #[test]
    fn clothes_use_face_pack_for_head_hits() {
        assert_eq!(clothes_pack(Some(hash("skel_head") as u32), false).0, PACK_FACE);
        assert_eq!(clothes_pack(None, true).0, PACK_BIG);
        assert_eq!(clothes_pack(Some(hash("skel_spine2") as u32), false).0, PACK_BODY);
    }
}
