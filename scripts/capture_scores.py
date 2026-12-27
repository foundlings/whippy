"""Score only the source files bearing diagnostics in each captured command."""
from oracle import compare


def score(logs, actual, names):
    results = {}
    scope = set()
    for key, expected in logs:
        files = {site.path for site in expected}
        if not files or key in results:
            raise ValueError(f"empty or repeated capture {key}")
        scope.update(files)
        results[key] = compare(expected, [site for site in actual if site.path in files], names)
    return {"logs": results, "outside": [vars(site) for site in actual if site.path not in scope]}
