<p align="center">
  <img src="docs/images/cover.jpg" alt="Bloodline VI" width="100%">
</p>

# Bloodline VI

**Realistic blood and gore for GTA VI story mode.**

Drops that fly along the bullet's path, pools that spread under bodies, blood on clothes where the bullet hit, and dismemberment from bullets and explosions. Pick a preset in the F3 menu or tune every option yourself. Every change applies at once, without a restart.

[**Download the latest release**](https://github.com/VERSACHIinc/Bloodline-VI/releases/latest)

## Screenshots

| Spreading pool | Blood on clothes |
|:---:|:---:|
| [<img src="docs/images/pool.jpg" alt="Pool of blood under a body on the road" width="420">](docs/images/pool.jpg) | [<img src="docs/images/bloody-clothes.jpg" alt="Blood on the clothes of a body in a parking lot" width="420">](docs/images/bloody-clothes.jpg) |

<p align="center">
  <a href="docs/images/road.jpg"><img src="docs/images/road.jpg" alt="Blood splattered across the road" width="100%"></a>
  <br>
  <b>Blood across the road</b>
</p>

## Features

- **Directional drops**: blood flies along the bullet's path, getting smaller and fewer the farther it lands
- **Spreading pools**: a pool grows under a body over a few seconds
- **Blood on clothes and skin** where the bullet hit, with its own stains for head hits
- **Lasting aftermath**: blood stays from 45 seconds to an hour, and up to 32 bodies stay where they fell
- **Wall splatter** behind the person who was hit
- **Wounded NPCs** limp after leg hits and leave a blood trail as they walk
- **Dismemberment** from bullets and explosions, built on Better Gore
- **Presets**: Light, Realistic, Hard and Maximum
- **F3 menu** in English and Russian, with a short explanation under every option

## Requirements

- GTA VI story mode under **VODKA**
- [**ScriptHook VI**](https://github.com/modpapi/scripthook-vi) **0.6.0 or newer**

## Install

1. Close the game.
2. Copy the `mods` folder from the archive into the `mods` folder next to `vodka.exe`. The archive does not touch ScriptHook VI.
3. Bloodline VI needs a few game functions that the default ScriptHook VI table doesn't name:
   - **ScriptHook VI 0.6.0**: also copy the `mods` folder from `optional/ScriptHook-VI-0.6.0`.
   - **Newer ScriptHook VI**: copy `extras/native_table_full.json` from your ScriptHook VI archive over `mods/shvi/natives/1794606036.json`.
4. Remove `UltraGore.asi`, `better_gore.asi` or `VodkaBlood.asi` from `mods/shvi/plugins` if you have them. Bloodline VI replaces them.
5. Start the game and press **F3**.

**Updating** from an earlier version: replace `mods/shvi/plugins/Bloodline.asi`. Your settings stay.

**Uninstalling**: delete `mods/shvi/plugins/Bloodline.asi`.

## Presets

| | Light | Realistic | Hard | Maximum |
|---|---|---|---|---|
| Floor drops | 4 | 8 | 12 | 16 |
| Blood size | 75 % | 100 % | 125 % | 200 % |
| Pool under bodies | Instant | Grows | Grows fast | Grows fast |
| Wall stains | 1 | 3 | 5 | 5 |
| Blood stays | 2 min | 5 min | 15 min | 60 min |
| Bodies kept | Game default | 16 | 16 | 32 |
| Dismemberment | Normal | More | More | All |
| Bullet gore | 2x | 12x | 25x | 50x |
| Explosion gore | 4x | 8x | 32x | 50x |

Realistic is the default. Change any option and the preset shows **Custom**. **R** in the menu restores the defaults.

## Menu

| Option | What it does |
|---|---|
| Language | English or Russian |
| Preset | Sets everything below at once |
| Floor drops | How many drops hit the floor after a hit |
| Blood size | Size of drops, pools and wall stains |
| Pool under bodies | The game's own pool, or one that spreads over 3 to 14 seconds |
| Wall stains | How many splatters reach the wall behind the target |
| Wall reach | How far away a wall can be and still get blood |
| Drop spread | How far drops scatter on the floor |
| Blood on clothes | Stains on clothes and skin where the bullet hit |
| Blood stays | How long blood and kept bodies remain |
| Bodies kept | How many bodies the game won't clean up |
| Targets per 75 ms | How many wounded are handled at once |
| Limp after leg hit | How long an NPC limps after a leg hit |
| Blood trail when walking | The wounded drip blood while they walk |
| Dismemberment | Which body parts can come off from gunshots |
| Bullet gore | How hard bullets tear the body |
| Explosion gore | How hard explosions tear the body |

## Troubleshooting

`mods/shvi/shvi.log` lists what started. Bloodline VI's lines start with `Bloodline VI:`.

- **"missing native"**: step 3 of the install was skipped.
- **"remove UltraGore.asi before starting"**: another blood mod is still installed, see step 4.
- **No F3 menu**: check that `overlay.off` isn't in `mods/shvi`.

## Changelog

- **1.1.0**: presets, and every setting now applies without a restart
- **1.0.1**: the archive no longer replaces ScriptHook VI. Works with 0.6.0 or newer
- **1.0.0**: first release

## Build

Needs Python 3, `rustc` with the `x86_64-pc-windows-msvc` target, `tar` and Linux x86-64.

```
python3 src/package.py
```

The script downloads pinned, hash-checked copies of the ScriptHook VI SDK, Better Gore and llvm-mingw, and writes `dist/Bloodline-VI-1.1.0.zip`.

## Credits and license

GPL-3.0-or-later, see [LICENSE.txt](LICENSE.txt).

Based on UltraGore and [Better Gore](https://github.com/BotzillaX/GTA-6-Better-Gore), using [ScriptHook VI](https://github.com/modpapi/scripthook-vi) and its NativeDB. Full credits in [Attribution.txt](Attribution.txt).
