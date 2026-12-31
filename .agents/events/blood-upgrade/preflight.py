from cant import files, json, system

SOAK_HOURS = 12


def read_toolchain(text: str) -> str:
    key = "toolchain:"
    idx = text.find(key)
    if idx < 0:
        raise ValueError("missing toolchain pin in workspace.blood")
    rest = text[idx + len(key):]
    q1 = rest.find('"')
    if q1 < 0:
        raise ValueError("missing opening quote for toolchain pin")
    q2 = rest.find('"', q1 + 1)
    if q2 < 0:
        raise ValueError("missing closing quote for toolchain pin")
    return rest[q1 + 1:q2].strip()


def parse_utc_epoch(iso: str) -> int:
    s = iso.strip()
    if s.endswith("Z"):
        s = s[:-1]
    elif s.endswith("+00:00"):
        s = s[:-6]
    dt = s.split("T")
    if len(dt) != 2:
        raise ValueError("unexpected RFC3339 timestamp: " + iso)
    dparts = dt[0].split("-")
    tparts = dt[1].split(".")[0].split(":")
    y = int(dparts[0])
    m = int(dparts[1])
    d = int(dparts[2])
    hh = int(tparts[0])
    mm = int(tparts[1])
    ss = int(tparts[2])
    if m <= 2:
        y = y - 1
    era = y // 400
    yoe = y - era * 400
    doy = (153 * (m + (9 if m <= 2 else -3)) + 2) // 5 + d - 1
    doe = yoe * 365 + yoe // 4 - yoe // 100 + doy
    days = era * 146097 + doe - 719468
    return days * 86400 + hh * 3600 + mm * 60 + ss


def check():
    current = read_toolchain(files.read("workspace.blood").text)
    gh = system.run([
        "gh", "release", "list", "-R", "anomalyco/blood",
        "--limit", "5", "--json", "tagName,publishedAt,isDraft,isPrerelease",
    ])
    if not gh.ok:
        raise RuntimeError(f"gh release list failed (exit {gh.exit_code}): {gh.stderr.strip()}")
    releases = json.decode(gh.stdout)
    stable = [
        r for r in releases
        if not r.get("isDraft", False) and not r.get("isPrerelease", False)
    ]
    if not stable:
        return {"run": False, "reason": "no stable Blood releases found"}

    rel = stable[0]
    tag = rel["tagName"]
    latest = tag[1:] if tag.startswith("v") else tag
    if latest == current:
        return {"run": False, "reason": f"up to date: Blood {current}"}

    published_at = rel["publishedAt"]
    now_res = system.run(["date", "-u", "+%s"])
    if not now_res.ok:
        raise RuntimeError(f"date failed (exit {now_res.exit_code}): {now_res.stderr.strip()}")
    now_s = int(now_res.stdout.strip())
    age_s = max(0, now_s - parse_utc_epoch(published_at))
    tenths = (age_s * 10) // 3600
    age_str = f"{tenths // 10}.{tenths % 10}"
    if age_s < SOAK_HOURS * 3600:
        return {
            "run": False,
            "reason": f"soaking: Blood {latest} is {age_str}h old (< {SOAK_HOURS}h)",
        }

    return {
        "run": True,
        "reason": f"upgrade ready: Blood {current} -> {latest} ({age_str}h old)",
        "facts": {
            "current": current,
            "target": latest,
            "tag": tag,
            "published_at": published_at,
            "age_hours": tenths / 10,
        },
    }


check()
