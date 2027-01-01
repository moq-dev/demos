#include "module/external_copies.h"

#include <cassert>

struct Copy {
    void *userdata;
    void (*submitted)(void *, bool);
};

int main() {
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
