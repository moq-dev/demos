#pragma once

#include <cstdlib>

// Even a skipped slot can have producer work in flight. A failed wait must
// never reach destruction, including when the device has been lost.
template <typename Slots, typename Wait, typename Destroy>
void release_slots(const Slots &slots, Wait wait, Destroy destroy) {
    for (const auto &slot : slots) {
        if (slot.last_signal && !wait(slot, 5000000000ULL)) std::abort();
    }
    for (const auto &slot : slots) destroy(slot);
}
