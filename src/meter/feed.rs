// SPDX-License-Identifier: GPL-3.0-or-later
//! Feed responsibilities for Health Mode.
use super::*;

// ---- the feed ----

/// Where `g13map health` writes: the runtime file.
pub fn path() -> Result<PathBuf, String> {
    crate::daemon::runtime_file("health")
}

/// Where feeders may write: the runtime file, and `health` under the state directory
/// (`~/.local/state/g13map/`). A game in Steam's container has a private `/run/user`,
/// only the home directory is shared with the host (found 2026-10-07 with DRG), so a
/// mod inside it reaches the meter through the second one.
pub fn paths() -> Vec<PathBuf> {
    crate::feed::pair("health")
}

/// Makes the state directory, so a feeder in a container has somewhere to write, and
/// the tuning file with its defaults, commented, if there is none yet.
pub fn prepare() {
    let _ = fs::create_dir_all(crate::state_dir());
    let _ = fs::create_dir_all(crate::config_dir().join("meter.d"));
    let p = Tuning::path();
    if !p.exists() {
        let _ = fs::write(p, Tuning::default().to_text());
    }
}

/// `VALUE` as a whole number of tenths, 0–`max` (for `dash 2.5`).
pub(super) fn tenths(text: &str, max: f64) -> Option<u8> {
    let v = text.parse::<f64>().ok()?;
    if !v.is_finite() || v < 0.0 {
        return None;
    }
    Some((v * 10.0).round().min(max * 10.0) as u8)
}

/// The percentage of `text` as `VALUE` or `VALUE/MAX`, rounded, 0–999.
pub(super) fn percent(text: &str) -> Option<u32> {
    let (v, max) = match text.split_once('/') {
        Some((v, m)) => (v.parse::<f64>().ok()?, m.parse::<f64>().ok()?),
        None => (text.parse::<f64>().ok()?, 100.0),
    };
    if !(v.is_finite() && max.is_finite()) || max <= 0.0 || v < 0.0 {
        return None;
    }
    Some((v / max * 100.0).round().clamp(0.0, 999.0) as u32)
}

/// A feed line, given when it was written: the state, or nothing for off, expired, or a
/// line that does not parse (a broken feeder is no feeder).
pub fn parse(text: &str, written: SystemTime, now: SystemTime) -> Option<State> {
    if text.split_whitespace().next() == Some("travel") {
        return Travel::parse(text, written, now).map(State::Travel);
    }
    if text.split_whitespace().next() == Some("adv") {
        return Adventure::parse(text, written, now).map(State::Adventure);
    }
    if text.split_whitespace().next() == Some("fort") {
        return Fortress::parse(text, written, now).map(State::Fortress);
    }
    let mut words = text.split_whitespace();
    let mut state = match words.next()? {
        "wait" => State::Wait,
        "off" => return None,
        v => State::health(percent(v)?),
    };
    while let Some(key) = words.next() {
        let value = words.next()?;
        match key {
            "shield" => match &mut state {
                State::Health { shield, .. } => *shield = percent(value)?,
                _ => return None,
            },
            "helmet" => match (&mut state, value) {
                (State::Health { helmet, .. }, "on") => *helmet = true,
                (State::Health { helmet, .. }, "off") => *helmet = false,
                _ => return None,
            },
            "regen" => {
                let State::Health { extra, .. } = &mut state else {
                    return None;
                };
                let target = |word| {
                    if word == "-" {
                        Some(None)
                    } else {
                        percent(word).map(Some)
                    }
                };
                extra.regen_health = target(value)?;
                extra.regen_armor = target(words.next()?)?;
            }
            "cap" | "rank" | "style" | "time" | "dash" | "rail" | "mana" | "defense" | "breath"
            | "battery" | "research" | "technology" | "attack" | "vehicle" | "pilot" => {
                let State::Health { extra, .. } = &mut state else {
                    return None;
                };
                match key {
                    "vehicle" => extra.vehicle = Label::parse(value)?,
                    "pilot" => extra.pilot = Some(percent(value)?),
                    "battery" => extra.battery = Some(percent(value)?.min(100) as u8),
                    "research" => extra.research = Some(percent(value)?.min(100) as u8),
                    "technology" => extra.technology = Label::parse(value)?,
                    "attack" => extra.attack = Some(value.parse::<u32>().ok()?.min(999)),
                    "cap" => extra.cap = Some(percent(value)?),
                    "rank" => extra.rank = Some(RANKS.iter().position(|r| *r == value)? as u8),
                    "style" => extra.style = Some(percent(value)?.min(100) as u8),
                    "time" => {
                        let s = value
                            .parse::<f64>()
                            .ok()
                            .filter(|s| s.is_finite() && *s >= 0.0)?;
                        extra.time = Some(s.min(359_999.0) as u32);
                    }
                    "dash" => extra.dash = Some(tenths(value, 3.0)?),
                    "mana" => extra.mana = Some(Resource::parse(value)?),
                    "breath" => extra.breath = Some(Resource::parse(value)?),
                    "defense" => extra.defense = Some(value.parse::<u32>().ok()?.min(999)),
                    _ => extra.rail = Some(percent(value)?.min(100) as u8),
                }
            }
            "ttl" => {
                crate::feed::fresh(value, written, now)?;
            }
            "deaths" => match &mut state {
                State::Health { extra, .. } => {
                    extra.deaths = Some(value.parse::<u32>().ok()?.min(999_999))
                }
                _ => return None,
            },
            "count" => {
                let State::Health { extra, .. } = &mut state else {
                    return None;
                };
                // `value` is the label word; the amount is the next word.
                let label = CountLabel::parse(value)?;
                let amount = words.next()?;
                let (value, max) = match amount.split_once('/') {
                    Some((v, m)) => (v.parse::<u32>().ok()?, m.parse::<u32>().ok()?),
                    None => (amount.parse::<u32>().ok()?, 0),
                };
                if amount.contains('/') && max == 0 {
                    return None; // an explicit /0 is nonsense, not "no gauge"
                }
                if let Some(slot) = extra.counts.iter_mut().find(|s| s.is_none()) {
                    *slot = Some(Count { label, value, max });
                }
            }
            "foe" => {
                let State::Health { extra, .. } = &mut state else {
                    return None;
                };
                let label = CountLabel::parse(value)?;
                let res = Resource::parse(words.next()?)?;
                extra.foe = Some(Foe {
                    label,
                    current: res.current,
                    max: res.maximum,
                });
            }
            "deck" => {
                let State::Health { extra, .. } = &mut state else {
                    return None;
                };
                // `value` is AT, then NEXT; the icons are every following 64-digit hex
                // word, so the deck is the last thing on a line (a `ttl` goes before it).
                let next = words.next()?;
                let icons: Vec<&str> = words.by_ref().collect();
                extra.deck = Some(Deck::parse(value, next, icons.into_iter())?);
            }
            _ => return None,
        }
    }
    Some(state)
}

pub fn read() -> Option<State> {
    crate::feed::newest(paths(), &["off"], parse)
}

/// Writes the feed (atomically: beside, then renamed) or, for `None`, removes every
/// feed file: no game.
pub fn write(state: Option<State>, ttl: Option<Duration>) -> Result<(), String> {
    let ttl = ttl.or_else(|| {
        matches!(
            state,
            Some(State::Fortress(_) | State::Adventure(_) | State::Travel(_))
        )
        .then(|| Duration::from_secs(6))
    });
    let p = path()?;
    let Some(state) = state else {
        return paths().iter().try_for_each(|p| crate::feed::remove(p));
    };
    let mut line = match state {
        State::Wait => "wait".to_string(),
        State::Fortress(fort) => fort.to_line(),
        State::Adventure(adv) => adv.to_line(),
        State::Travel(travel) => travel.to_line(),
        State::Health {
            pct,
            shield,
            helmet,
            extra,
        } => {
            let mut s = format!(
                "{pct} shield {shield}{}",
                if helmet { " helmet on" } else { "" }
            );
            if !extra.vehicle.as_str().is_empty() {
                s.push_str(&format!(" vehicle {}", extra.vehicle.as_str()));
            }
            if let Some(pilot) = extra.pilot {
                s.push_str(&format!(" pilot {pilot}"));
            }
            if let Some(c) = extra.cap {
                s.push_str(&format!(" cap {c}"));
            }
            if extra.regen_health.is_some() || extra.regen_armor.is_some() {
                let token = |p: Option<u32>| p.map_or_else(|| "-".to_string(), |p| p.to_string());
                s.push_str(&format!(
                    " regen {} {}",
                    token(extra.regen_health),
                    token(extra.regen_armor)
                ));
            }
            if let Some(r) = extra.rank {
                s.push_str(&format!(" rank {}", RANKS[r as usize % RANKS.len()]));
            }
            if let Some(v) = extra.style {
                s.push_str(&format!(" style {v}"));
            }
            if let Some(t) = extra.time {
                s.push_str(&format!(" time {t}"));
            }
            if let Some(d) = extra.dash {
                s.push_str(&format!(" dash {}.{}", d / 10, d % 10));
            }
            if let Some(r) = extra.rail {
                s.push_str(&format!(" rail {r}"));
            }
            if let Some(m) = extra.mana {
                s.push_str(&format!(" mana {}/{}", m.current, m.maximum));
            }
            if let Some(d) = extra.defense {
                s.push_str(&format!(" defense {d}"));
            }
            if let Some(b) = extra.breath {
                s.push_str(&format!(" breath {}/{}", b.current, b.maximum));
            }
            if let Some(b) = extra.battery {
                s.push_str(&format!(" battery {b}"));
            }
            if let Some(r) = extra.research {
                s.push_str(&format!(" research {r}"));
            }
            if !extra.technology.as_str().is_empty() {
                s.push_str(&format!(" technology {}", extra.technology.as_str()));
            }
            if let Some(a) = extra.attack {
                s.push_str(&format!(" attack {a}"));
            }
            if let Some(d) = extra.deaths {
                s.push_str(&format!(" deaths {d}"));
            }
            for c in extra.counts.iter().flatten() {
                if c.max > 0 {
                    s.push_str(&format!(
                        " count {} {}/{}",
                        c.label.as_str(),
                        c.value,
                        c.max
                    ));
                } else {
                    s.push_str(&format!(" count {} {}", c.label.as_str(), c.value));
                }
            }
            if let Some(f) = extra.foe {
                s.push_str(&format!(
                    " foe {} {}/{}",
                    f.label.as_str(),
                    f.current,
                    f.max
                ));
            }
            s
        }
    };
    if let Some(ttl) = ttl {
        line.push_str(&format!(" ttl {}", ttl.as_secs().max(1)));
    }
    crate::feed::write_line(&p, &line)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::Sandbox;

    fn write_at(path: &Path, text: &str, written: SystemTime) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
        fs::File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(written)
            .unwrap();
        assert_eq!(fs::metadata(path).unwrap().modified().unwrap(), written);
    }

    #[test]
    fn newer_off_suppresses_older_live_feed() {
        let _sandbox = Sandbox::new("feed-newer-off");
        let t1 = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        let t2 = t1 + Duration::from_secs(1);
        write_at(&crate::state_dir().join("health"), "100\n", t1);
        write_at(&path().unwrap(), "off\n", t2);

        // T2 explicitly ends the game; the no-TTL health left at T1 cannot revive it.
        assert_eq!(read(), None);
    }

    #[test]
    fn regen_targets_parse() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(1);
        for (line, health, armor) in [
            // 9 of 12 is 75%, and 7 of 16 is 43.75%, rounded to 44%.
            ("50 shield 20 regen 9/12 7/16 ttl 9", Some(75), Some(44)),
            ("50 shield 20 regen - 65", None, Some(65)),
            ("50 shield 20 regen 80 -", Some(80), None),
            ("50 shield 20", None, None),
        ] {
            let Some(State::Health {
                pct, shield, extra, ..
            }) = parse(line, now, now)
            else {
                panic!("expected a health state for {line}");
            };
            assert_eq!((pct, shield), (50, 20), "{line}");
            assert_eq!(
                (extra.regen_health, extra.regen_armor),
                (health, armor),
                "{line}"
            );
        }
        for line in ["50 regen 80", "50 regen 80 1/0", "50 regen bad -"] {
            assert!(parse(line, now, now).is_none(), "{line}");
        }
    }

    #[test]
    fn regen_targets_survive_writing_a_health_line() {
        let _sandbox = Sandbox::new("feed-regen");
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(1);
        let state = parse("50 shield 20 regen - 7/16", now, now);
        assert!(state.is_some());
        write(state, None).unwrap();
        assert_eq!(read(), state);
    }

    #[test]
    fn counts_and_deaths_parse() {
        // Hand-derived: 65% health, 3 deaths, skulltulas 45/100, and a maxless counter.
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(1);
        let state = parse(
            "65 shield 0 deaths 3 count SKULL 45/100 count POE 7 ttl 9",
            now,
            now,
        )
        .unwrap();
        let State::Health { pct, extra, .. } = state else {
            panic!("expected a health state");
        };
        assert_eq!(pct, 65);
        assert_eq!(extra.deaths, Some(3));
        let skull = extra.counts[0].expect("first counter present");
        assert_eq!(skull.label.as_str(), "SKULL");
        assert_eq!((skull.value, skull.max), (45, 100));
        let poe = extra.counts[1].expect("second counter present");
        assert_eq!((poe.label.as_str(), poe.value, poe.max), ("POE", 7, 0));
        assert!(extra.counts[2].is_none());
        // Garbage in a count word rejects the whole line (a broken feeder is no feeder).
        assert!(parse("65 shield 0 count SKULL x ttl 9", now, now).is_none());
        assert!(parse("65 shield 0 count SKULL 45/0 ttl 9", now, now).is_none());
        // The lock-on foe overrides with an enemy HP gauge.
        let fight = parse("88 shield 0 foe STALFOS 4/8 ttl 9", now, now).unwrap();
        let State::Health { extra, .. } = fight else {
            panic!("expected a health state");
        };
        let foe = extra.foe.expect("foe present");
        assert_eq!(
            (foe.label.as_str(), foe.current, foe.max),
            ("STALFOS", 4, 8)
        );
    }

    #[test]
    fn feed_ordering_handles_ties_garbage_expiry_and_missing_files() {
        let _sandbox = Sandbox::new("feed-ordering");
        let t1 = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        let t2 = t1 + Duration::from_secs(1);
        let live = Some(State::health(100));
        // Expectations follow the file contract: valid newest wins, shutdown wins
        // a tie, broken data is skipped, and a missing file carries no instruction.
        let cases = [
            (
                "state off newer",
                Some(("100", t1)),
                Some(("off", t2)),
                None,
            ),
            (
                "runtime off older",
                Some(("off", t1)),
                Some(("100", t2)),
                live,
            ),
            (
                "state off older",
                Some(("100", t2)),
                Some(("off", t1)),
                live,
            ),
            (
                "runtime off tied",
                Some(("off", t1)),
                Some(("100", t1)),
                None,
            ),
            ("state off tied", Some(("100", t1)), Some(("off", t1)), None),
            (
                "live tie prefers runtime",
                Some(("100", t1)),
                Some(("70", t1)),
                live,
            ),
            (
                "newer state live",
                Some(("70", t1)),
                Some(("100", t2)),
                live,
            ),
            ("both off", Some(("off", t2)), Some(("off", t1)), None),
            ("both off tied", Some(("off", t1)), Some(("off", t1)), None),
            (
                "runtime garbage",
                Some(("garbage", t2)),
                Some(("100", t1)),
                live,
            ),
            (
                "state garbage",
                Some(("100", t1)),
                Some(("garbage", t2)),
                live,
            ),
            ("empty runtime", Some(("", t2)), Some(("100", t1)), live),
            (
                "runtime expired",
                Some(("70 ttl 1", t2)),
                Some(("100", t1)),
                None,
            ),
            (
                "state expired",
                Some(("100", t1)),
                Some(("70 ttl 1", t2)),
                None,
            ),
            (
                "expired wait",
                Some(("wait ttl 1", t2)),
                Some(("100", t1)),
                None,
            ),
            (
                "expiry tied",
                Some(("100", t1)),
                Some(("70 ttl 1", t1)),
                None,
            ),
            (
                "older expiry",
                Some(("70 ttl 1", t1)),
                Some(("100", t2)),
                live,
            ),
            (
                "garbage after expiry",
                Some(("70 ttl 1 bogus 7", t2)),
                Some(("100", t1)),
                live,
            ),
            (
                "invalid TTL",
                Some(("70 ttl bogus", t2)),
                Some(("100", t1)),
                live,
            ),
            (
                "zero TTL invalid",
                Some(("70 ttl 0", t2)),
                Some(("100", t1)),
                live,
            ),
            ("state missing", Some(("100", t1)), None, live),
            ("runtime missing", None, Some(("100", t1)), live),
            ("runtime off alone", Some(("off", t1)), None, None),
            ("state off alone", None, Some(("off", t1)), None),
            ("both missing", None, None, None),
        ];
        let runtime = path().unwrap();
        let state = crate::state_dir().join("health");
        for (name, runtime_record, state_record, expected) in cases {
            write(None, None).unwrap();
            if let Some((text, written)) = runtime_record {
                write_at(&runtime, text, written);
            }
            if let Some((text, written)) = state_record {
                write_at(&state, text, written);
            }
            assert_eq!(read(), expected, "{name}");
        }
    }

    #[test]
    fn expired_structured_feeds_suppress_older_health_but_broken_ones_do_not() {
        let _sandbox = Sandbox::new("feed-structured-expiry");
        let t1 = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        let t2 = t1 + Duration::from_secs(1);
        write_at(&crate::state_dir().join("health"), "100", t1);
        let runtime = path().unwrap();
        for line in [
            "fort 1 session 1 pop 84 care 6 inf 2 walk 3 hand 1 rags 17 worn 26 weather snow temp 9998 freeze freezing severity 2 alert 0 detail URIST_NEEDS_CRUTCH ttl 6",
            "adv 1 session 10 unit 281 name GUKI condition READY effort RESTED blood 100 wounds 0 walk 1 hand 1 allies 0/1/0 pets 0/23/0 severity 0 alert 0 phase 1 detail NO_ACTIVE_CONDITIONS ttl 6",
            "travel 1 session 20 unit 1309 name ELANA food 0 water 0 rest 0 activity WALKING allies 3 pets 4 phase 1 detail HEALTH_UNAVAILABLE_WHILE_TRAVELLING ttl 6",
        ] {
            write_at(&runtime, line, t2);
            assert_eq!(read(), None, "expired: {line}");
            // Even an expired record must validate all its required fields.
            write_at(&runtime, &line.replace("session", "bogus"), t2);
            assert_eq!(read(), Some(State::health(100)), "broken: {line}");
        }
    }
}
