#include "module/external_copies.h"

#include "module/release_slots.h"

#include <cassert>
#include <cstdint>
#ifdef __linux__
#include <csignal>
#include <sys/wait.h>
#include <unistd.h>
#endif

struct Copy {
    void *userdata;
    void (*submitted)(void *, bool);
};

void test_release_slots() {
    struct Slot { uint64_t last_signal; };
    Slot slots[] = {{0}, {17}, {23}};
    int waited = 0, destroyed = 0;
    release_slots(slots, [&](Slot slot, uint64_t timeout) {
        assert(slot.last_signal && timeout == 5000000000ULL);
        ++waited;
        return true;
    }, [&](Slot) { ++destroyed; });
    assert(waited == 2 && destroyed == 3);
#ifdef __linux__
    const pid_t child = fork();
    assert(child != -1);
    if (!child) {
        release_slots(slots, [](Slot slot, uint64_t) { return slot.last_signal != 23; },
                [](Slot) { _exit(1); }); // No destroy calls after timeout.
        _exit(2);
    }
    int status;
    assert(waitpid(child, &status, 0) == child);
    assert(WIFSIGNALED(status) && WTERMSIG(status) == SIGABRT);
#endif
}

int main() {
    test_release_slots();
    int submitted = 0;
    int cancelled = 0;
    auto complete = [](void *data, bool success) {
        auto &count = *static_cast<int *>(data);
        count += success ? 1 : -1;
    };
    {
        ExternalCopies<Copy> first, second;
        first.record({&cancelled, complete});
        first.finish(false); // Re-begin without a submit.
        assert(cancelled == -1);
        first.record({&submitted, complete});
        second.record({&submitted, complete});
        {
            ExternalCopies<Copy> batch;
            batch.take(first);
            batch.take(second);
            batch.finish(true);
        }
        assert(submitted == 2 && first.empty() && second.empty());
        first.record({&cancelled, complete});
        {
            ExternalCopies<Copy> batch;
            batch.take(first);
            batch.finish(false); // vkQueueSubmit failed.
        }
        assert(cancelled == -2);
        second.record({&cancelled, complete});
        {
            ExternalCopies<Copy> batch;
            batch.take(second); // Flush failed before submission.
        }
        assert(cancelled == -3);
        first.record({&cancelled, complete}); // Pool freed without submission.
    }
    assert(submitted == 2 && cancelled == -4);
}
