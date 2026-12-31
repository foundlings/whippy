"""Compare standard collection `as_ptr` casts with pinned Clippy in both profiles."""
from collections import Counter
from pathlib import Path

from profile_controls import compare_profiles

source = Path("corpus/typed/as_ptr_cast_mut.rs")
lint = "clippy::as_ptr_cast_mut"
known = Counter((lint, line, 13, level) for line, level in [
    (20, "warning"),
    (21, "warning"),
    (24, "warning"),
    (27, "warning"),
    (35, "warning"),
    (53, "error"),
])
compare_profiles(source, (lint,), Counter(), known)
