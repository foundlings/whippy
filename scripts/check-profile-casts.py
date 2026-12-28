"""Compare cast policy and exercise cache invalidation across profile changes."""
from collections import Counter
from pathlib import Path

from profile_controls import compare_profiles

source = Path("corpus/typed/profile_casts.rs")
truncation = "clippy::cast_possible_truncation"
sign = "clippy::cast_sign_loss"
known = Counter((truncation, n, 13, "warning") for n in (5, 6, 7, 9, 11, 13, 14, 17, 20))
known.update((sign, n, 17, "error") for n in (25, 26))
native = Counter((truncation, n, 13, "warning") for n in (6, 7, 20))
compare_profiles(source, (truncation, sign), native, known)
