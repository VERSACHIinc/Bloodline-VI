// SPDX-License-Identifier: GPL-3.0-or-later
use core::ffi::CStr;
use core::sync::atomic::{AtomicU32, Ordering};

type Text = [&'static CStr; 2];
const LANGS: [Text; 2] = [[c"English", c"English"], [c"Русский", c"Русский"]];
const DROPS: [Text; 5] = [[c"Off", c"Выкл"], [c"4", c"4"], [c"8", c"8"], [c"12", c"12"], [c"16", c"16"]];
const SIZES: [Text; 5] = [[c"75 %", c"75 %"], [c"100 %", c"100 %"], [c"125 %", c"125 %"], [c"150 %", c"150 %"], [c"200 %", c"200 %"]];
const POOLS: [Text; 5] = [[c"Off", c"Выкл"], [c"Instant", c"Сразу"], [c"Grows slowly", c"Растёт медленно"], [c"Grows", c"Растёт обычно"], [c"Grows fast", c"Растёт быстро"]];
const SWITCH: [Text; 2] = [[c"Off", c"Выкл"], [c"On", c"Вкл"]];
const LIMITS: [Text; 4] = [[c"1", c"1"], [c"2", c"2"], [c"4", c"4"], [c"8", c"8"]];
const WALLS: [Text; 4] = [[c"Off", c"Выкл"], [c"1", c"1"], [c"3", c"3"], [c"5", c"5"]];
const REACH: [Text; 3] = [[c"2 m", c"2 м"], [c"3 m", c"3 м"], [c"5 m", c"5 м"]];
const SPREAD: [Text; 3] = [[c"Tight", c"Узко"], [c"Normal", c"Обычно"], [c"Wide", c"Широко"]];
const KEEP: [Text; 5] = [[c"45 s", c"45 с"], [c"2 min", c"2 мин"], [c"5 min", c"5 мин"], [c"15 min", c"15 мин"], [c"60 min", c"60 мин"]];
const BODIES: [Text; 4] = [[c"Game default", c"Как в игре"], [c"8", c"8"], [c"16", c"16"], [c"32", c"32"]];
const GAIT: [Text; 4] = [[c"Off", c"Выкл"], [c"4 s", c"4 с"], [c"8 s", c"8 с"], [c"15 s", c"15 с"]];
const PRESETS: [Text; 5] = [[c"Light", c"Лёгкий"], [c"Realistic", c"Реалистичный"], [c"Hard", c"Жёсткий"], [c"Maximum", c"Максимум"], [c"Custom", c"Свой"]];
const CUT: [Text; 3] = [[c"Normal", c"Обычно"], [c"More", c"Больше"], [c"All", c"Все"]];
const BULLETS: [Text; 5] = [[c"2x", c"2x"], [c"6x", c"6x"], [c"12x", c"12x"], [c"25x", c"25x"], [c"50x", c"50x"]];
const BOOM: [Text; 5] = [[c"4x", c"4x"], [c"8x", c"8x"], [c"16x", c"16x"], [c"32x", c"32x"], [c"50x", c"50x"]];
pub const GORE: usize = 14;
const PRESET_ROW: usize = 1;
type Row = (Text, &'static [Text], [Text; 2]);
const ROWS: [Row; 17] = [
    ([c"Language", c"Язык"], &LANGS, [[c"Menu language.", c"Язык меню."], [c"", c""]]),
    ([c"Preset", c"Пресет"], &PRESETS, [[c"Sets everything below at once.", c"Настраивает всё ниже одним пунктом."], [c"Change any item and it becomes Custom.", c"Поменяешь пункт, и станет «Свой»."]]),
    ([c"Floor drops", c"Капли на полу"], &DROPS, [[c"How many drops hit the floor after", c"Сколько капель падает на пол после"], [c"a hit. They fly along the bullet.", c"попадания. Летят по ходу пули."]]),
    ([c"Blood size", c"Размер следов крови"], &SIZES, [[c"Size of drops, pools and wall stains.", c"Размер капель, луж и пятен на стенах."], [c"Above 150 % looks more like a movie.", c"Больше 150 % уже кино, а не реализм."]]),
    ([c"Pool under bodies", c"Лужа под трупом"], &POOLS, [[c"Instant: the game's own pool.", c"«Сразу»: обычная лужа игры."], [c"Grows: spreads over 3 to 14 seconds.", c"«Растёт»: растекается за 3–14 секунд."]]),
    ([c"Wall stains (max.)", c"Пятна на стенах (макс.)"], &WALLS, [[c"How many splatters reach the wall", c"Сколько брызг летит на стену"], [c"behind the person who was hit.", c"за спиной у того, в кого попали."]]),
    ([c"Wall reach", c"Дальность до стены"], &REACH, [[c"How far away a wall can be", c"Как далеко может быть стена,"], [c"and still get blood on it.", c"чтобы на неё долетела кровь."]]),
    ([c"Drop spread", c"Разлёт капель"], &SPREAD, [[c"How far drops scatter on the floor.", c"Как далеко разлетаются капли по полу."], [c"Tight looks the most realistic.", c"«Узко» выглядит реалистичнее всего."]]),
    ([c"Blood on clothes", c"Кровь на одежде"], &SWITCH, [[c"Blood stains on clothes and skin", c"Пятна крови на одежде и коже"], [c"where the bullet hit.", c"там, куда попала пуля."]]),
    ([c"Blood stays", c"Кровь держится"], &KEEP, [[c"How long blood stays on floors and walls,", c"Сколько кровь лежит на полу и стенах"], [c"and how long kept bodies remain.", c"и сколько остаются удержанные трупы."]]),
    ([c"Bodies kept (max.)", c"Трупы остаются (макс.)"], &BODIES, [[c"How many bodies the game won't clean up.", c"Сколько трупов игра не будет убирать."], [c"Game default: cleaned up as usual.", c"«Как в игре»: убирает как обычно."]]),
    ([c"Targets per 75 ms", c"Целей за 75 мс"], &LIMITS, [[c"How many wounded are handled at once.", c"Сколько раненых обрабатывать за раз."], [c"More looks better but costs more.", c"Больше: красивее, но тяжелее для ПК."]]),
    ([c"Limp after leg hit", c"Хромота после ранения в ногу"], &GAIT, [[c"How many seconds an NPC limps", c"Сколько секунд NPC хромает"], [c"after being shot in the leg.", c"после попадания в ногу."]]),
    ([c"Blood trail when walking", c"Кровавый след при ходьбе"], &SWITCH, [[c"The wounded leave drops on the floor", c"Раненый оставляет капли на полу,"], [c"while they walk.", c"пока ходит."]]),
    ([c"Dismemberment", c"Отрывание конечностей"], &CUT, [[c"What can come off from gunshots.", c"Что может оторваться от выстрелов."], [c"All: any part of the body.", c"«Все»: любые части тела."]]),
    ([c"Bullet gore", c"Гор от пуль"], &BULLETS, [[c"How hard bullets tear the body.", c"Насколько сильно пули рвут тело."], [c"More: pieces come off more often.", c"Больше: чаще отрывает куски."]]),
    ([c"Explosion gore", c"Гор от взрывов"], &BOOM, [[c"How hard explosions tear the body.", c"Насколько сильно взрывы рвут тело."], [c"More: blown apart more often.", c"Больше: чаще разносит на части."]]),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    pub lang: u32,
    pub drops: u32,
    pub size: u32,
    pub pool: u32,
    pub walls: u32,
    pub reach: u32,
    pub spread: u32,
    pub clothes: bool,
    pub keep: u32,
    pub bodies: u32,
    pub limit: u32,
    pub gait: u32,
    pub trail: bool,
    pub cut: u32,
    pub bullets: u32,
    pub boom: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: 0,
            drops: 2,
            size: 1,
            pool: 3,
            walls: 2,
            reach: 0,
            spread: 0,
            clothes: true,
            keep: 2,
            bodies: 2,
            limit: 2,
            gait: 2,
            trail: true,
            cut: 1,
            bullets: 2,
            boom: 1,
        }
    }
}

const fn values(
    drops: u32, size: u32, pool: u32, walls: u32, reach: u32, spread: u32, clothes: bool, keep: u32,
    bodies: u32, limit: u32, gait: u32, trail: bool, cut: u32, bullets: u32, boom: u32,
) -> Settings {
    Settings {
        lang: 0, drops, size, pool, walls, reach, spread, clothes, keep, bodies, limit, gait, trail, cut,
        bullets, boom,
    }
}

const PRESET_VALUES: [Settings; 4] = [
    values(1, 0, 1, 1, 0, 0, true, 1, 0, 1, 1, false, 0, 0, 0),
    values(2, 1, 3, 2, 0, 0, true, 2, 2, 2, 2, true, 1, 2, 1),
    values(3, 2, 4, 3, 1, 1, true, 3, 2, 2, 3, true, 1, 3, 3),
    values(4, 4, 4, 3, 2, 2, true, 4, 3, 3, 3, true, 2, 4, 4),
];

impl Settings {
    pub const ROWS: usize = ROWS.len();

    pub fn choices(row: usize) -> u32 {
        ROWS[row].1.len() as u32
    }

    pub fn index(self, row: usize) -> u32 {
        [
            self.lang,
            self.preset(),
            self.drops,
            self.size,
            self.pool,
            self.walls,
            self.reach,
            self.spread,
            self.clothes as u32,
            self.keep,
            self.bodies,
            self.limit,
            self.gait,
            self.trail as u32,
            self.cut,
            self.bullets,
            self.boom,
        ][row]
    }

    pub fn set(&mut self, row: usize, value: u32) {
        match row {
            0 => self.lang = value,
            1 => {
                if let Some(&preset) = PRESET_VALUES.get(value as usize) {
                    *self = Self { lang: self.lang, ..preset };
                }
            }
            2 => self.drops = value,
            3 => self.size = value,
            4 => self.pool = value,
            5 => self.walls = value,
            6 => self.reach = value,
            7 => self.spread = value,
            8 => self.clothes = value != 0,
            9 => self.keep = value,
            10 => self.bodies = value,
            11 => self.limit = value,
            12 => self.gait = value,
            13 => self.trail = value != 0,
            14 => self.cut = value,
            15 => self.bullets = value,
            _ => self.boom = value,
        }
    }

    pub fn preset(self) -> u32 {
        PRESET_VALUES
            .iter()
            .position(|p| Self { lang: self.lang, ..*p } == self)
            .unwrap_or(PRESET_VALUES.len()) as u32
    }

    fn change(&mut self, row: usize, delta: i32) {
        let choices = if row == PRESET_ROW { PRESET_VALUES.len() } else { Self::choices(row) as usize };
        let current = self.index(row).min(choices as u32);
        let next = if row == PRESET_ROW && current as usize == choices {
            if delta > 0 { 0 } else { choices as u32 - 1 }
        } else {
            (current as i32 + delta).rem_euclid(choices as i32) as u32
        };
        self.set(row, next);
    }

    pub fn gore_differs(self, other: Self) -> bool {
        (GORE..ROWS.len()).any(|row| self.index(row) != other.index(row))
    }

    pub fn scale(self) -> f32 {
        [0.75, 1.0, 1.25, 1.5, 2.0][self.size as usize]
    }

    pub fn drop_count(self) -> usize {
        [0, 4, 8, 12, 16][self.drops as usize]
    }

    pub fn gait_ms(self) -> u32 {
        [0, 4000, 8000, 15000][self.gait as usize]
    }

    pub fn wall_range(self) -> f32 {
        [2., 3., 5.][self.reach as usize]
    }

    pub fn spread_factor(self) -> f32 {
        [0.65, 1., 1.4][self.spread as usize]
    }

    pub fn life(self) -> f32 {
        [45., 120., 300., 900., 3600.][self.keep as usize]
    }

    pub fn pool_growth_ms(self) -> Option<u32> {
        [None, Some(0), Some(14000), Some(7000), Some(3500)][self.pool as usize]
    }

    pub fn max_bodies(self) -> usize {
        [0, 8, 16, 32][self.bodies as usize]
    }

    pub fn bullet_factor(self) -> u32 {
        [2, 6, 12, 25, 50][self.bullets as usize]
    }

    pub fn boom_factor(self) -> u32 {
        [4, 8, 16, 32, 50][self.boom as usize]
    }

    pub fn boom_range(self) -> f32 {
        [2., 3., 3., 4., 4.][self.boom as usize]
    }

    pub fn boom_chance(self) -> f32 {
        [1.5, 2., 4., 8., 10.][self.boom as usize]
    }

    pub fn level(self) -> u32 {
        self.cut.min(2) + 1
    }
}

#[derive(Default)]
pub struct Menu {
    pub draft: Option<Settings>,
    row: usize,
    pub failed: bool,
    #[cfg(windows)]
    pub effects_unavailable: bool,
}

pub const F3: u32 = 0x72;
pub const ENTER: u32 = 0x0d;
const ESC: u32 = 0x1b;
const LEFT: u32 = 0x25;
const UP: u32 = 0x26;
const RIGHT: u32 = 0x27;
const DOWN: u32 = 0x28;
const RESET: u32 = 0x52;
const MENU_KEYS: [u32; 8] = [F3, ENTER, ESC, LEFT, UP, RIGHT, DOWN, RESET];
const CLOSED: u32 = u32::MAX;

fn enqueue(keys: u32, key: u32) -> Option<u32> {
    if keys == CLOSED {
        return (key == F3).then_some(F3);
    }
    let shift = 32 - (keys.leading_zeros() / 8) * 8;
    if shift == 32 && matches!(key, ESC | F3) {
        return Some(if keys & 0xff == F3 {
            F3 | (ESC << 8)
        } else {
            ESC
        });
    }
    key.checked_shl(shift).map(|new| keys | new)
}

struct Keyboard {
    held: AtomicU32,
    keys: AtomicU32,
}

impl Keyboard {
    const fn new() -> Self {
        Self {
            held: AtomicU32::new(0),
            keys: AtomicU32::new(CLOSED),
        }
    }

    fn event(&self, vk: u32, down: bool) {
        let Some(index) = MENU_KEYS.iter().position(|&key| key == vk) else {
            return;
        };
        let bit = 1 << index;
        if !down {
            self.held.fetch_and(!bit, Ordering::Relaxed);
        } else if self.held.fetch_or(bit, Ordering::Relaxed) & bit == 0 {
            let _ = self
                .keys
                .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |keys| {
                    enqueue(keys, vk)
                });
        }
    }

    fn pop(&self) -> u32 {
        self.keys
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |keys| {
                (keys != CLOSED && keys != 0).then_some(keys >> 8)
            })
            .unwrap_or_default()
            & 0xff
    }

    fn close(&self) {
        self.keys.store(CLOSED, Ordering::Relaxed);
    }
}

impl Menu {
    pub fn key(&mut self, key: u32, current: Settings) -> Option<Settings> {
        let Some(draft) = &mut self.draft else {
            if key == F3 {
                self.draft = Some(current);
                self.failed = false;
                self.row = 0;
            }
            return None;
        };
        match key {
            ESC | F3 => self.draft = None,
            RESET => {
                *draft = Settings::default();
                self.failed = false;
            }
            UP => self.row = (self.row + ROWS.len() - 1) % ROWS.len(),
            DOWN => self.row = (self.row + 1) % ROWS.len(),
            LEFT | RIGHT => draft.change(self.row, if key == RIGHT { 1 } else { -1 }),
            ENTER => return Some(*draft),
            _ => {}
        }
        None
    }
}

#[cfg(windows)]
mod overlay {
    use super::*;
    use crate::{Api, hash};

    const RECT: u64 = 0x5649_0000_0000_0000 | hash("UI_DRAW_RECT");
    const TEXT: u64 = 0x5649_0000_0000_0000 | hash("UI_DRAW_TEXT");
    static INPUT: Keyboard = Keyboard::new();

    extern "C" fn keyboard(vk: u32, down: i32, _: *mut core::ffi::c_void) {
        INPUT.event(vk, down != 0);
    }

    fn bits(v: f32) -> u64 {
        v.to_bits() as u64
    }

    impl Menu {
        pub fn register(api: &Api, lang: u32) {
            if crate::config::overlay_enabled()
                && (api.exists)(RECT) != 0
                && (api.exists)(TEXT) != 0
                && (api.keyboard)(keyboard, core::ptr::null_mut()) == 0
            {
                (api.log)(c"Bloodline VI: F3 menu registered".as_ptr());
                let hello = [c"Bloodline VI   F3: settings", c"Bloodline VI   F3: настройки"];
                (api.notify)(hello[lang.min(1) as usize].as_ptr(), 4000);
            } else {
                (api.log)(c"Bloodline VI: menu unavailable, edit Bloodline.ini".as_ptr());
            }
        }

        pub fn poll(&mut self, api: &Api, current: &mut Settings) {
            let before = self.draft;
            if before.is_some() {
                (api.block_input)(1);
            }
            if let Some(next) = self.key(INPUT.pop(), *current) {
                if crate::config::save(next) {
                    if next.gore_differs(*current) {
                        crate::gore_update(next);
                    }
                    *current = next;
                    self.draft = None;
                    let l = next.lang.min(1) as usize;
                    let message = [c"Bloodline VI: saved", c"Bloodline VI: сохранено"][l];
                    (api.notify)(message.as_ptr(), 3500);
                    (api.log)(message.as_ptr());
                } else {
                    self.failed = true;
                }
            }
            let Some(draft) = self.draft else {
                if before.is_some() {
                    INPUT.close();
                }
                return;
            };
            if before.is_none() {
                (api.block_input)(1);
            }
            self.draw(api, draft);
        }

        fn draw(&self, api: &Api, draft: Settings) {
            const ROW: f32 = 0.036;
            const TOP: f32 = 0.14;
            let l = draft.lang.min(1) as usize;
            let rect = |y, h, color| {
                api.invoke(RECT, &[bits(0.66), bits(y), bits(0.31), bits(h), color]);
            };
            let text = |s: &CStr, y, size, right: bool, bold: bool, color| {
                api.invoke(
                    TEXT,
                    &[
                        s.as_ptr() as u64,
                        bits(if right { 0.957 } else { 0.673 }),
                        bits(y),
                        bits(size),
                        bold as u64,
                        color,
                        2 * right as u64,
                    ],
                );
            };
            let white = 0xf0f0f5ff;
            let muted = 0xbebec8ff;
            let footer = TOP + ROWS.len() as f32 * ROW;
            rect(0.085, footer + 0.125, 0x0e0e14f5);
            text(c"Bloodline VI", 0.098, 0.46, false, true, white);
            text([c"R   Defaults", c"R   По умолчанию"][l], 0.105, 0.28, true, false, muted);
            for (i, &(label, choices, _)) in ROWS.iter().enumerate() {
                let top = TOP + i as f32 * ROW;
                let selected = self.row == i;
                if selected {
                    rect(top, ROW, 0xb3122eff);
                } else if i == GORE || i == 1 {
                    rect(top, 0.002, 0x3a3a46ff);
                }
                let color = if selected { 0xffffffff } else { white };
                text(label[l], top + 0.007, 0.29, false, selected, color);
                text(choices[draft.index(i) as usize][l], top + 0.007, 0.29, true, true, color);
            }
            let about = ROWS[self.row].2;
            text(about[0][l], footer + 0.008, 0.27, false, false, white);
            text(about[1][l], footer + 0.03, 0.27, false, false, white);
            let hint = if self.failed {
                [c"Could not save. Check Bloodline.ini.", c"Не удалось сохранить. Проверь Bloodline.ini."]
            } else if self.effects_unavailable {
                [c"Some effects are unavailable, see shvi.log.", c"Часть эффектов недоступна, см. shvi.log."]
            } else {
                [c"Arrows: select and change", c"Стрелки: выбор и изменение"]
            };
            text(hint[l], footer + 0.062, 0.26, false, false, muted);
            text([c"Enter   Save", c"Enter   Сохранить"][l], footer + 0.093, 0.29, false, true, white);
            text([c"Esc   Cancel", c"Esc   Отмена"][l], footer + 0.093, 0.29, true, false, muted);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_keys_cannot_crowd_out_f3() {
        let input = Keyboard::new();
        for key in [LEFT, UP, RIGHT, DOWN, RESET, ENTER, ESC, F3, DOWN] {
            input.event(key, true);
            input.event(key, false);
        }
        assert_eq!(input.pop(), F3);
        assert_eq!(input.pop(), DOWN);
        assert_eq!(input.pop(), 0);
    }

    #[test]
    fn held_keys_repeat_only_after_their_own_release() {
        let input = Keyboard::new();
        for key in [0x10, F3, RESET, F3, RESET] {
            input.event(key, true);
        }
        input.event(RESET, false);
        input.event(F3, true);
        input.event(RESET, true);
        assert_eq!(input.pop(), F3);
        assert_eq!(input.pop(), RESET);
        assert_eq!(input.pop(), RESET);
        assert_eq!(input.pop(), 0);
    }

    #[test]
    fn closing_discards_queued_input_without_rearming_held_keys() {
        let input = Keyboard::new();
        input.event(F3, true);
        assert_eq!(input.pop(), F3);
        input.event(F3, false);
        input.event(ESC, true);
        input.event(F3, true);
        input.event(DOWN, true);
        assert_eq!(input.pop(), ESC);
        input.close();
        input.event(F3, true);
        input.event(RESET, true);
        assert_eq!(input.pop(), 0);
        input.event(F3, false);
        input.event(F3, true);
        assert_eq!(input.pop(), F3);
        assert_eq!(input.pop(), 0);
    }

    #[test]
    fn quick_arrows_do_not_replace_the_open_key() {
        let keys = [F3, DOWN, LEFT, ENTER]
            .into_iter()
            .fold(0, |q, k| enqueue(q, k).unwrap());
        assert!(enqueue(keys, RIGHT).is_none());
        assert_eq!(enqueue(keys, ESC), Some(F3 | (ESC << 8)));
        assert_eq!(enqueue(0x28282828, ESC), Some(ESC));
        assert_eq!(
            keys.to_le_bytes(),
            [F3 as u8, DOWN as u8, LEFT as u8, ENTER as u8]
        );
    }

    #[test]
    fn closed_menu_ignores_game_input_and_cancel_discards_edits() {
        let mut menu = Menu::default();
        let original = Settings::default();
        for key in [RIGHT, UP, ENTER, ESC] {
            assert_eq!(menu.key(key, original), None);
            assert!(menu.draft.is_none());
        }
        for key in [F3, DOWN, RIGHT, ESC, F3] {
            menu.key(key, original);
        }
        assert_eq!(menu.key(ENTER, original), Some(original));
    }

    #[test]
    fn every_setting_round_trips_through_its_displayed_choices() {
        let base = Settings::default();
        for row in (0..ROWS.len()).filter(|&r| r != PRESET_ROW) {
            assert!(base.index(row) < Settings::choices(row));
            let mut value = base;
            let choices = Settings::choices(row);
            for step in 1..=choices {
                value.change(row, 1);
                assert_eq!(value.index(row), (base.index(row) + step) % choices);
                for other in 0..ROWS.len() {
                    if other != row && other != PRESET_ROW {
                        assert_eq!(value.index(other), base.index(other));
                    }
                }
            }
            assert_eq!(value, base);
        }
    }

    #[test]
    fn reset_restores_defaults_and_gore_rows_need_restart() {
        let mut menu = Menu::default();
        let original = Settings { drops: 0, ..Settings::default() };
        for key in [F3, RIGHT, RESET] {
            menu.key(key, original);
        }
        assert_eq!(menu.draft, Some(Settings::default()));
        let mut gore = Settings::default();
        assert!(!gore.gore_differs(Settings::default()));
        gore.drops = 4;
        assert!(!gore.gore_differs(Settings::default()));
        gore.cut = 2;
        assert!(gore.gore_differs(Settings::default()));
        assert_eq!(Settings::default().pool_growth_ms(), Some(7000));
    }

    #[test]
    fn presets_cycle_and_hand_edits_become_custom() {
        assert_eq!(Settings::default().preset(), 1);
        let mut s = Settings { lang: 1, ..Settings::default() };
        assert_eq!(s.preset(), 1);
        for want in [2, 3, 0, 1] {
            s.change(PRESET_ROW, 1);
            assert_eq!(s.preset(), want);
            assert_eq!(s.lang, 1);
        }
        s.change(2, 1);
        assert_eq!(s.preset(), 4);
        assert_eq!(s.index(PRESET_ROW), 4);
        s.change(PRESET_ROW, 1);
        assert_eq!(s.preset(), 0);
        s.change(2, 1);
        s.change(PRESET_ROW, -1);
        assert_eq!(s.preset(), 3);
        for (i, a) in PRESET_VALUES.iter().enumerate() {
            for b in &PRESET_VALUES[i + 1..] {
                assert_ne!(a, b);
            }
            for row in (0..ROWS.len()).filter(|&r| r != PRESET_ROW) {
                assert!(a.index(row) < Settings::choices(row));
            }
        }
        assert_eq!(PRESET_VALUES[3].level(), 3);
    }
}
