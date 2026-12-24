# Bloodline VI

Realistic blood and gore for GTA VI story mode, for VODKA with ScriptHook VI 0.6.0 or newer.

- Floor drops fly along the bullet's path instead of square pool decals
- Pools that spread under bodies
- Blood on clothes and skin where the bullet hit
- Blood and bodies stay as long as you choose
- Wall splatter, limping after leg hits, blood trails from the wounded
- Dismemberment from bullets and explosions, built on Better Gore
- Presets: Light, Realistic, Hard, Maximum
- F3 menu in English and Russian, changes apply without a restart

## Install

Install [ScriptHook VI](https://github.com/modpapi/scripthook-vi) 0.6.0 or newer first, then download [releases/Bloodline-VI-1.1.0.zip](releases/Bloodline-VI-1.1.0.zip). The archive does not replace ScriptHook VI. Copy its `mods` folder next to `vodka.exe` with the game closed, and follow step 2 of [INSTALL.txt](INSTALL.txt) for the native table. Press F3 in game.

## Build

Needs Python 3, `rustc` with the `x86_64-pc-windows-msvc` target, `tar` and Linux x86-64.

```
python3 src/package.py
```

The script downloads pinned, hash-checked copies of the ScriptHook VI SDK, Better Gore and llvm-mingw, and writes `dist/Bloodline-VI-1.1.0.zip`.

## License

GPL-3.0-or-later. Based on UltraGore and Better Gore. See [Attribution.txt](Attribution.txt).
