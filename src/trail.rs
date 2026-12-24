// SPDX-License-Identifier: GPL-3.0-or-later
use crate::surfaces::floor_decal;
#[cfg(windows)]
use crate::{Api, COORDS, DECAL, EXISTS, HEALTH, HEIGHT, ON_FOOT};
use crate::{Ped, distance_squared, unpack, valid_position};

const DURATION_MS: u32 = 4_000;
const POLL_MS: u32 = 250;
const SPACING: f32 = 1.25;
#[cfg(windows)]
const MAX_DROPS: usize = 2;

#[derive(Default)]
struct Track {
    ped: Ped,
    since: u32,
    anchor_time: u32,
    anchor: [u64; 2],
}

impl Track {
    fn active(&self, now: u32) -> bool {
        self.ped != [0, 0] && now.wrapping_sub(self.since) < DURATION_MS
    }

    fn advance(
        &mut self,
        now: u32,
        position: [u64; 2],
        height: f32,
        scale: f32,
        life: f32,
    ) -> Option<[u64; 20]> {
        let elapsed = now.wrapping_sub(self.anchor_time).clamp(POLL_MS, 750);
        let max_step = 4.0 * elapsed as f32 / POLL_MS as f32;
        if !(0.0..=2.5).contains(&height)
            || distance_squared(position, Some(self.anchor)) > max_step * max_step
        {
            self.ped = [0, 0];
            return None;
        }
        let [x, y, z] = unpack(position);
        let [ax, ay, _] = unpack(self.anchor);
        let (dx, dy) = (x - ax, y - ay);
        if dx * dx + dy * dy < SPACING * SPACING {
            return None;
        }
        self.anchor = position;
        self.anchor_time = now;
        let age = now.wrapping_sub(self.since) as f32 / DURATION_MS as f32;
        let size = scale * (0.16 - 0.08 * age);
        Some(floor_decal(
            [x - dx * 0.15, y - dy * 0.15, z - height + 0.02],
            size,
            life,
        ))
    }
}

#[derive(Default)]
pub struct Trails {
    slots: [Track; 6],
    last_poll: Option<u32>,
    #[cfg(windows)]
    first: usize,
}

impl Trails {
    pub fn pending(&self) -> bool {
        self.slots.iter().any(|slot| slot.ped != [0, 0])
    }

    pub fn hit(&mut self, ped: Ped, position: [u64; 2], now: u32) {
        if ped == [0, 0] || !valid_position(position) {
            return;
        }
        let slot = self
            .slots
            .iter()
            .position(|track| track.ped == ped)
            .or_else(|| self.slots.iter().position(|track| !track.active(now)));
        if let Some(i) = slot {
            let track = &mut self.slots[i];
            if track.ped == ped && track.active(now) {
                track.since = now;
                return;
            }
            self.slots[i] = Track {
                ped,
                since: now,
                anchor_time: now,
                anchor: position,
            };
        }
    }

    fn poll_due(&mut self, now: u32) -> bool {
        if self
            .last_poll
            .is_some_and(|t| now.wrapping_sub(t) < POLL_MS)
        {
            return false;
        }
        self.last_poll = Some(now);
        true
    }

    #[cfg(windows)]
    pub fn poll(&mut self, api: &Api, now: u32, scale: f32, life: f32) {
        if !self.poll_due(now) {
            return;
        }
        let mut drops = 0;
        let count = self.slots.len();
        for offset in 0..count {
            let track = &mut self.slots[(self.first + offset) % count];
            if !track.active(now) {
                track.ped = [0, 0];
                continue;
            }
            let Some((position, height)) = sample(api, track.ped) else {
                track.ped = [0, 0];
                continue;
            };
            if let Some(args) = track.advance(now, position, height, scale, life) {
                api.invoke(DECAL, &args);
                drops += 1;
                if drops == MAX_DROPS {
                    self.first = (self.first + offset + 1) % count;
                    break;
                }
            }
        }
    }
}

#[cfg(windows)]
fn sample(api: &Api, ped: Ped) -> Option<([u64; 2], f32)> {
    if !api.flag(EXISTS, &ped)?
        || !api.human_npc(ped)?
        || !api.flag(ON_FOOT, &ped)?
        || api.scalar(HEALTH, &ped)? as i32 <= 0
    {
        return None;
    }
    let args = [ped[0], ped[1], 0];
    let position = api.position(COORDS, &args)?;
    let height = f32::from_bits(api.scalar(HEIGHT, &args)?);
    Some((position, height))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::surfaces::pack;

    #[test]
    fn motion_accumulates_horizontally_and_drops_taper_behind_the_ped() {
        let mut trails = Trails::default();
        let point = |x, z| pack([x, 1., z]);
        trails.hit([1, 0], point(0., 2.), 0);
        let track = &mut trails.slots[0];
        assert!(track.advance(250, point(0., 4.), 1., 1., 30.).is_none());
        assert!(track.advance(500, point(0.7, 2.), 1., 1., 30.).is_none());
        let first = track.advance(750, point(2., 2.), 1., 1., 30.).unwrap();
        assert_eq!(unpack([first[1], first[2]]), [1.7, 1., 1.02]);
        assert_eq!(f32::from_bits(first[13] as u32), 30.);
        assert!(track.advance(1000, point(2., 2.), 1., 1., 30.).is_none());
        let last = track.advance(3750, point(4., 2.), 1., 1., 30.).unwrap();
        assert!(last[7] > 0 && f32::from_bits(last[7] as u32) < f32::from_bits(first[7] as u32));
        assert!(track.advance(3900, point(20., 2.), 1., 1., 30.).is_none());
        assert!(!track.active(3900));
    }

    #[test]
    fn a_delayed_scan_allows_running_but_rejects_teleports() {
        let mut trails = Trails::default();
        trails.hit([1, 0], pack([0., 1., 1.]), 0);
        let track = &mut trails.slots[0];
        assert!(track.advance(750, pack([6., 1., 1.]), 1., 1., 30.).is_some());
        assert!(track.advance(1000, pack([12., 1., 1.]), 1., 1., 30.).is_none());
    }

    #[test]
    fn repeated_hits_do_not_erase_progress_between_drops() {
        let mut trails = Trails::default();
        assert!(!trails.pending());
        let point = |x| pack([x, 1., 1.]);
        trails.hit([1, 2], point(0.), 0);
        assert!(trails.pending());
        trails.hit([1, 2], point(0.9), 200);
        assert!(trails.slots[0].advance(300, point(1.3), 1., 1., 30.).is_some());
        trails.hit([1, 2], point(10.), 5000);
        assert_eq!(trails.slots[0].anchor, point(10.));
    }

    #[test]
    fn timer_wrap_refresh_and_slot_reuse() {
        let mut trails = Trails::default();
        let start = u32::MAX - 99;
        let point = pack([1.; 3]);
        assert!(trails.poll_due(start));
        assert!(!trails.poll_due(149));
        assert!(trails.poll_due(150));
        for i in 1..=7 {
            trails.hit([i, 0], point, start);
        }
        assert!(trails.slots.iter().all(|track| track.ped[0] <= 6));
        trails.hit([1, 0], point, 150);
        assert!(trails.slots[1].active(3899));
        assert!(!trails.slots[1].active(3900));
        trails.hit([7, 0], point, 3900);
        assert!(trails.slots[0].active(3900));
        assert_eq!(trails.slots[1].ped, [7, 0]);
    }
}
