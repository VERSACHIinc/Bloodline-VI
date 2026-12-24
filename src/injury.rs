// SPDX-License-Identifier: GPL-3.0-or-later
#[cfg(windows)]
use crate::{Api, EXISTS, HEALTH, LOCO, MISSION, ON_FOOT, TIMER};
use crate::{Ped, hash};

const POLL_MS: u32 = 150;
const LEGS: [u32; 6] = [
    hash("skel_l_thigh") as u32,
    hash("skel_r_thigh") as u32,
    hash("skel_l_calf") as u32,
    hash("skel_r_calf") as u32,
    hash("skel_l_foot") as u32,
    hash("skel_r_foot") as u32,
];

pub fn leg(bone: u32) -> bool {
    LEGS.contains(&bone)
}

#[derive(Default)]
struct Injury {
    ped: Ped,
    since: u32,
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Ineligible,
    Mission,
    OnFoot,
    InVehicleOrFalling,
}

impl Injury {
    fn finish(&mut self, now: u32, duration_ms: u32, status: Option<State>) -> Option<Ped> {
        let state = status?;
        if state == State::OnFoot && now.wrapping_sub(self.since) < duration_ms {
            return None;
        }
        let ped = core::mem::take(&mut self.ped);
        (state != State::Ineligible).then_some(ped)
    }
}

#[derive(Default)]
pub struct Injuries {
    slots: [Injury; 8],
    last_poll: Option<u32>,
    #[cfg(windows)]
    reported: bool,
}

impl Injuries {
    fn poll_due(&mut self, now: u32, duration_ms: u32) -> bool {
        if duration_ms == 0 {
            self.last_poll = None;
            return true;
        }
        if self
            .last_poll
            .is_some_and(|t| now.wrapping_sub(t) < POLL_MS)
        {
            return false;
        }
        self.last_poll = Some(now);
        true
    }

    fn track(&mut self, ped: Ped, now: u32) -> bool {
        if let Some(slot) = self.slots.iter_mut().find(|slot| slot.ped == ped) {
            slot.since = now;
            return false;
        }
        let Some(slot) = self.slots.iter_mut().find(|slot| slot.ped == [0, 0]) else {
            return false;
        };
        *slot = Injury { ped, since: now };
        true
    }
}

#[cfg(windows)]
fn state(api: &Api, ped: Ped) -> Option<State> {
    if ped == [0, 0]
        || !api.flag(EXISTS, &ped)?
        || !api.human_npc(ped)?
        || api.scalar(HEALTH, &ped)? as i32 <= 0
    {
        return Some(State::Ineligible);
    }
    if api.flag(MISSION, &ped)? {
        return Some(State::Mission);
    }
    Some(if api.flag(ON_FOOT, &ped)? {
        State::OnFoot
    } else {
        State::InVehicleOrFalling
    })
}

#[cfg(windows)]
impl Injuries {
    pub fn hit(&mut self, api: &Api, ped: Ped, bone: u32) {
        if leg(bone)
            && let Some(now) = api.scalar(TIMER, &[])
            && state(api, ped) == Some(State::OnFoot)
            && self.track(ped, now)
        {
            api.invoke(LOCO, &[ped[0], ped[1], 1, 1.0f32.to_bits() as u64]);
            api.log_once(&mut self.reported, c"Bloodline VI: injured gait requested");
        }
    }

    pub fn poll(&mut self, api: &Api, duration_ms: u32) {
        if self.slots.iter().all(|slot| slot.ped == [0, 0]) {
            return;
        }
        let now = if duration_ms == 0 {
            0
        } else {
            let Some(time) = api.scalar(TIMER, &[]) else {
                return;
            };
            time
        };
        if !self.poll_due(now, duration_ms) {
            return;
        }
        for slot in &mut self.slots {
            if slot.ped != [0, 0]
                && let Some([lo, hi]) = slot.finish(now, duration_ms, state(api, slot.ped))
            {
                api.invoke(LOCO, &[lo, hi, 0, 1.0f32.to_bits() as u64]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leg_filter_excludes_unknown_and_unrelated_bones() {
        assert!(LEGS.contains(&(hash("SKEL_R_Calf") as u32)));
        assert!(!LEGS.contains(&0));
        assert!(!LEGS.contains(&(hash("skel_l_hand") as u32)));
    }

    #[test]
    fn repeated_hits_refresh_across_wrap_without_evicting_anyone() {
        let mut injuries = Injuries::default();
        for i in 1..=8 {
            assert!(injuries.track([1, i], 100));
        }
        assert!(!injuries.track([1, 9], 200));
        let start = u32::MAX - 10;
        assert!(!injuries.track([1, 1], start));
        let slot = &mut injuries.slots[0];
        assert_eq!(
            slot.finish(start.wrapping_add(3499), 3500, Some(State::OnFoot)),
            None
        );
        assert_eq!(
            slot.finish(start.wrapping_add(3500), 3500, Some(State::OnFoot)),
            Some([1, 1])
        );
        assert!(injuries.track([1, 9], 9000));
    }

    #[test]
    fn disabling_and_vehicle_entry_reset_only_valid_npcs() {
        let ped = [42, 3];
        for (duration, state, reset) in [
            (0, State::OnFoot, Some(ped)),
            (8000, State::InVehicleOrFalling, Some(ped)),
            (8000, State::Mission, Some(ped)),
            (0, State::Ineligible, None),
            (1, State::Ineligible, None),
        ] {
            let mut slot = Injury { ped, since: 10 };
            assert_eq!(slot.finish(12, duration, None), None);
            assert_eq!(slot.ped, ped);
            assert_eq!(slot.finish(12, duration, Some(state)), reset);
            assert_eq!(slot.ped, [0, 0]);
        }
    }

    #[test]
    fn polling_is_throttled_across_wrap_but_disabling_is_immediate() {
        let mut injuries = Injuries::default();
        let start = u32::MAX - 75;
        assert!(injuries.poll_due(start, 8000));
        assert!(!injuries.poll_due(start, 8000));
        assert!(!injuries.poll_due(start.wrapping_add(149), 8000));
        assert!(injuries.poll_due(start.wrapping_add(150), 8000));
        assert!(injuries.poll_due(start.wrapping_add(151), 0));
        assert!(injuries.poll_due(start.wrapping_add(151), 8000));
    }
}
