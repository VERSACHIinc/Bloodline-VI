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

void apply_sections(std::uint8_t* hit) {
    const auto wanted = sections(active_level);
    if (wanted == original_sections) return;
    auto* mask = hit + 3;
    const auto before = ReadImm(mask);
    if (before != original_sections)
        return Log("regular limb sections: skipped unexpected filter %08X", static_cast<unsigned>(before));
    if (!WriteImm(mask, wanted))
        return Log("regular limb sections: write failed (VirtualProtect %lu)", GetLastError());
    regular_sections = {mask, original_sections};
    applied_sections = wanted;
    const auto actual = ReadImm(mask);
    if (actual != wanted) {
        Log("regular limb sections: readback failed, expected %08X, got %08X",
            static_cast<unsigned>(wanted), static_cast<unsigned>(actual));
        return restore_sections("rollback");
    }
    Log("regular limb sections: level %u, readback %08X", active_level, static_cast<unsigned>(actual));
}

void restore_sections(const char* action) {
    const auto [mask, original] = regular_sections;
    if (!mask) return;
    const auto current = ReadImm(mask);
    if (current == applied_sections) {
        if (!WriteImm(mask, original))
            return Log("regular limb sections: %s restore failed (VirtualProtect %lu)", action, GetLastError());
        const auto actual = ReadImm(mask);
        if (actual != original) {
            Log("regular limb sections: %s restore failed, expected %08X, got %08X",
                action, static_cast<unsigned>(original), static_cast<unsigned>(actual));
            if (actual == applied_sections) return;
        }
    } else if (current != original) {
        Log("regular limb sections: %s skipped, filter changed to %08X", action, static_cast<unsigned>(current));
    }
    regular_sections = {};
}
}

extern "C" int register_limbs(const char* data, std::size_t length, std::uint32_t level) {
    active_level = level;
    active_profile.assign(data, length);
    return shvi::api()->script_register(SHVI_THIS_MODULE, ScriptMain, nullptr);
}
