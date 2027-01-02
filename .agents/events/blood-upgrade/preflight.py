import datetime
import re
from cant import files, json, system

SOAK_HOURS = 12.0
COMPILER_TAG_RE = re.compile(r"^v([0-9]+)\.([0-9]+)\.([0-9]+)$")


def parse_semver(version):
    m = re.match(r"^([0-9]+)\.([0-9]+)\.([0-9]+)$", version)
    return (int(m.group(1)), int(m.group(2)), int(m.group(3))) if m else None


def check():
    pin = re.search(r'toolchain:\s*"([^"]+)"', files.read("workspace.blood").text)
    if not pin:
        raise ValueError("missing toolchain pin in workspace.blood")
    current = pin.group(1).strip()

    gh = system.run([
        "gh", "release", "list", "-R", "anomalyco/blood",
        "--limit", "100", "--json", "tagName,publishedAt,isDraft,isPrerelease",
    ])
    if not gh.ok:
        raise RuntimeError(f"gh release list failed (exit {gh.exit_code}): {gh.stderr.strip()}")

    releases = json.decode(gh.stdout)
    stable = []
    for r in releases:
        if r.get("isDraft", False) or r.get("isPrerelease", False):
            continue
        m = COMPILER_TAG_RE.match(r.get("tagName", ""))
        if not m:
            continue
        ver = (int(m.group(1)), int(m.group(2)), int(m.group(3)))
        stable.append((ver, r))
    if not stable:
        return {"run": False, "reason": "no stable Blood compiler releases found"}

    stable.sort(key=lambda item: item[0], reverse=True)
    latest_ver, rel = stable[0]
    tag = rel["tagName"]
    latest = tag[1:]
    cur_ver = parse_semver(current)
    if latest == current or (cur_ver is not None and latest_ver <= cur_ver):
        return {"run": False, "reason": f"up to date: Blood {current}"}
    if latest == current:
        return {"run": False, "reason": f"up to date: Blood {current}"}

    published_at = rel["publishedAt"]
    pub = datetime.datetime.fromisoformat(published_at.replace("Z", "+00:00"))
    now = datetime.datetime.now(datetime.timezone.utc)
    age_h = max(0.0, (now - pub).total_seconds() / 3600.0)
    if age_h < SOAK_HOURS:
        return {
            "run": False,
            "reason": f"soaking: Blood {latest} is {age_h:.1f}h old (< 12h)",
        }

    return {
        "run": True,
        "reason": f"upgrade ready: Blood {current} -> {latest} ({age_h:.1f}h old)",
        "facts": {
            "current": current,
            "target": latest,
            "tag": tag,
            "published_at": published_at,
            "age_hours": round(age_h, 1),
        },
    }


check()
