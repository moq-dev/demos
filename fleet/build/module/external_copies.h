#pragma once

#include <vector>

// Each recorded copy owns one notification until it is transferred to a
// submission. Abandoning either owner must cancel the producer's lease.
template <typename Copy>
class ExternalCopies {
    std::vector<Copy> copies;

public:
    ExternalCopies() = default;
    ExternalCopies(const ExternalCopies &) = delete;
    ExternalCopies &operator=(const ExternalCopies &) = delete;
    ~ExternalCopies() { finish(false); }

    void record(const Copy &copy) { copies.push_back(copy); }
    void take(ExternalCopies &source) {
        copies.insert(copies.end(), source.copies.begin(), source.copies.end());
        source.copies.clear();
    }

    bool empty() const { return copies.empty(); }
    auto begin() const { return copies.begin(); }
    auto end() const { return copies.end(); }

    void finish(bool success) {
        // Remove callbacks before invoking them, including on buffer reset.
        std::vector<Copy> pending;
        pending.swap(copies);
        for (const Copy &copy : pending) {
            copy.submitted(copy.userdata, success);
        }
    }
};
