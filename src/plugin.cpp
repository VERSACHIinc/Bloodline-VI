// SPDX-License-Identifier: GPL-3.0-or-later
#include <shvi/shvi.hpp>
#include <limits>
#include <sstream>

extern "C" int bloodline_start(const shvi_api*, void*);

static std::string active_profile;
static std::uint32_t active_level;

constexpr int visual_gain(int gain, float factor, bool maximum) {
    if (gain < 0 || !(factor >= 0.0f)) return gain;
    const double scaled = gain == 0 ? 0.0 : static_cast<double>(gain) * factor + 0.5;
    if (scaled >= std::numeric_limits<int>::max()) return std::numeric_limits<int>::max();
    return maximum && scaled < 100 ? 100 : static_cast<int>(scaled);
}

constexpr float visual_chance(float chance, float factor, bool maximum) {
    return maximum || chance * factor > 1.0f ? 1.0f : chance * factor;
}

static_assert(visual_gain(1, 50, true) == 100 && visual_gain(1, 2, false) == 2);
static_assert(visual_gain(-1, 50, true) == -1 && visual_gain(10, 50, true) >= visual_gain(10, 12, false));
static_assert(visual_gain(0, 50, true) == 100 && visual_gain(3, 1.5f, false) == 5);
static_assert(visual_gain(INT32_MAX, 50, false) == INT32_MAX && visual_gain(INT32_MAX - 1, 1, false) == INT32_MAX - 1);
static_assert(visual_gain(2, std::numeric_limits<float>::max(), true) == INT32_MAX);
static_assert(visual_gain(1, std::numeric_limits<float>::quiet_NaN(), false) == 1);
static_assert(visual_chance(0.01f, 1, true) == 1 && visual_chance(0.25f, 2, false) == 0.5f);

namespace {
void apply_sections(std::uint8_t* hit);
void restore_sections(const char* action = "unload");
}

#include "limbs.inc"

namespace {
constexpr std::int32_t original_sections = static_cast<std::int32_t>(0xffff924fu);
constexpr std::int32_t sections(std::uint32_t level) {
    if (level == 3) return -1;
    if (level == 2) return static_cast<std::int32_t>(0xffffb6dfu);
    return original_sections;
}

constexpr bool check_sections() {
    for (int i = 0; i < 4; ++i) {
        const auto limb = kLimbAll[i];
        if ((limb & sections(1)) != (1ull << (3 + 3 * i))) return false;
        if ((limb & sections(2)) != (limb ^ kLimbAttach[i])) return false;
        if ((limb & sections(3)) != limb) return false;
    }
    return ((sections(1) ^ sections(3)) & ~0x7ff8) == 0;
}
static_assert(check_sections());
static_assert(sections(0) == original_sections && sections(4) == original_sections);

Patch regular_sections;
std::int32_t applied_sections;

bool write_sections(std::int32_t wanted) {
    auto* mask = regular_sections.imm;
    if (!mask) return false;
    const auto current = ReadImm(mask);
    if (current == wanted) return true;
    if (current != original_sections && current != applied_sections) {
        Log("regular limb sections: skipped, filter changed to %08X", static_cast<unsigned>(current));
        return false;
    }
    if (!WriteImm(mask, wanted)) {
        Log("regular limb sections: write failed (VirtualProtect %lu)", GetLastError());
        return false;
    }
    applied_sections = wanted;
    return ReadImm(mask) == wanted;
}

void apply_sections(std::uint8_t* hit) {
    auto* mask = hit + 3;
    const auto before = ReadImm(mask);
    if (before != original_sections)
        return Log("regular limb sections: skipped unexpected filter %08X", static_cast<unsigned>(before));
    regular_sections = {mask, original_sections};
    applied_sections = original_sections;
    if (!write_sections(sections(active_level))) return restore_sections("rollback");
    Log("regular limb sections: level %u, readback %08X", active_level, static_cast<unsigned>(ReadImm(mask)));
}

void restore_sections(const char* action) {
    const auto [mask, original] = regular_sections;
    if (!mask) return;
    const auto current = ReadImm(mask);
    if (current == applied_sections) {
        if (!WriteImm(mask, original))
            return Log("regular limb sections: %s restore failed (VirtualProtect %lu)", action, GetLastError());
    } else if (current != original) {
        Log("regular limb sections: %s skipped, filter changed to %08X", action, static_cast<unsigned>(current));
    }
    regular_sections = {};
}
}

extern "C" void bloodline_gore_update(std::uint32_t level, float bullets, float boom, float range, float chance) {
    active_level = level;
    const auto factor = [](float f) { return f > 0.0f && f <= 50.0f ? f : 1.0f; };
    g_set.bulletFactor = factor(bullets);
    g_set.boomFactor = factor(boom);
    g_set.boomRange = range >= 0.5f && range <= 10.0f ? range : 1.0f;
    g_set.boomChance = chance > 0.0f && chance <= 10.0f ? chance : 1.0f;
    write_sections(sections(level));
    g_tablesMs = 0;
}

extern "C" int register_limbs(const char* data, std::size_t length, std::uint32_t level) {
    active_level = level;
    active_profile.assign(data, length);
    return shvi::api()->script_register(SHVI_THIS_MODULE, ScriptMain, nullptr);
}
