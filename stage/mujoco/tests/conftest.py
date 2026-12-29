import os

from hypothesis import HealthCheck, settings

# Derandomized so `just ci` is repeatable, and without deadlines so a busy host cannot fail it.
# FUZZ_CASES widens the search.
settings.register_profile(
    "repeatable",
    max_examples=int(os.environ.get("FUZZ_CASES") or 128),
    derandomize=True,
    database=None,
    deadline=None,
    suppress_health_check=[HealthCheck.too_slow],
)
settings.load_profile("repeatable")
