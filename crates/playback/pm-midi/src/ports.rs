//! Picking a port by name, apart from any MIDI device: what `--midi-out NAME` matches, and what
//! the keys that cycle through the ports choose next.

/// The names to list ports by, from the names the system gives them in its order: each name
/// once, a name the system repeats (two of the same device, or the pair of ports of a loopback)
/// numbered from its second, `NAME #2`, in the system's order. Not sorted: the result lines up
/// with the system's list, so a name finds its port again.
pub fn unique_names(system: &[String]) -> Vec<String> {
    let mut names: Vec<String> = Vec::with_capacity(system.len());
    for name in system {
        let seen = system
            .iter()
            .take(names.len())
            .filter(|n| *n == name)
            .count();
        names.push(match seen {
            0 => name.clone(),
            n => format!("{name} #{}", n + 1),
        });
    }
    names
}

/// The port `pattern` names among `names`: the one named exactly so, else the first whose name
/// equals it or contains it ignoring case. `names` are in the order the list shows them.
pub fn find_port<'a>(names: &'a [String], pattern: &str) -> Option<&'a str> {
    let lower = pattern.to_lowercase();
    names
        .iter()
        .find(|name| *name == pattern)
        .or_else(|| names.iter().find(|name| name.to_lowercase() == lower))
        .or_else(|| {
            names
                .iter()
                .find(|name| name.to_lowercase().contains(&lower))
        })
        .map(String::as_str)
}

/// Parts of the names the systems give their own software ports: synthesizers and loopbacks
/// that come with the system, not a device or a program the player set up. Matched ignoring case.
const SOFTWARE_PORTS: &[&str] = &[
    // Windows' own synthesizers: the old one, and Windows MIDI Services' "General MIDI Synth".
    "gs wavetable",
    "general midi synth",
    // Windows MIDI Services' app loopback pair; the word stays English in every language.
    "loopback",
    // macOS's inter-application bus and Linux's ALSA thru port.
    "iac driver",
    "midi through",
];

/// Whether a port is one of the system's own software ports ([`SOFTWARE_PORTS`]), which the
/// keys that cycle through the ports pass over. A port list still shows them, and a name given
/// on the command line still finds them.
pub fn is_software_port(name: &str) -> bool {
    let name = name.to_lowercase();
    SOFTWARE_PORTS.iter().any(|part| name.contains(part))
}

/// The ports the cycling keys go through: every port but the system's software ones.
pub fn device_ports(names: Vec<String>) -> Vec<String> {
    names
        .into_iter()
        .filter(|name| !is_software_port(name))
        .collect()
}

/// The choice after `current` in the cycle "none, then each of `names`": `None` is the built-in
/// synthesizer for an output, no input for an input. A `current` that is a pattern rather than
/// a name counts as the port it matches; one that matches none starts the cycle over.
pub fn next_choice(names: &[String], current: Option<&str>) -> Option<String> {
    let at = match current {
        None => 0,
        Some(pattern) => find_port(names, pattern)
            .and_then(|name| names.iter().position(|n| n == name))
            .map_or(names.len(), |i| i + 1),
    };
    let next = (at + 1) % (names.len() + 1);
    next.checked_sub(1).map(|i| names[i].clone())
}

/// A port name kept short enough for the status line: at most `max` characters, with an
/// ellipsis where it was cut (and no space before it).
pub fn short_name(name: &str, max: usize) -> String {
    if name.chars().count() <= max {
        return name.to_owned();
    }
    let mut short: String = name.chars().take(max.saturating_sub(1)).collect();
    short.truncate(short.trim_end().len());
    short.push('…');
    short
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cycle_passes_over_the_systems_software_ports() {
        let names: Vec<String> = [
            "Digital Keyboard-1",
            "General MIDI Synth",
            "Loopback Padrão de Aplicativo (",
            "Loopback Padrão de Aplicativo ( #2",
            "MD-BT01",
            "Microsoft GS Wavetable Synth",
            "IAC Driver Bus 1",
            "Midi Through Port-0",
            "loopMIDI Port",
        ]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
        let devices = device_ports(names);
        assert_eq!(devices, ["Digital Keyboard-1", "MD-BT01", "loopMIDI Port"]);
        assert_eq!(
            next_choice(&devices, None).as_deref(),
            Some("Digital Keyboard-1")
        );
        assert_eq!(
            next_choice(&devices, Some("MD-BT01")).as_deref(),
            Some("loopMIDI Port")
        );
        assert_eq!(next_choice(&devices, Some("loopMIDI Port")), None);
        assert_eq!(
            next_choice(&devices, Some("Microsoft GS Wavetable Synth")),
            None,
            "from a software port chosen in the list, the cycle starts over"
        );
    }

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn a_pattern_matches_exactly_first_then_ignoring_case_then_within() {
        let list = names(&["Keystation 49", "Port 1", "Port 10", "port 1"]);
        assert_eq!(find_port(&list, "Port 1"), Some("Port 1"));
        assert_eq!(find_port(&list, "port 1"), Some("port 1"), "exact wins");
        assert_eq!(find_port(&list, "PORT 10"), Some("Port 10"));
        assert_eq!(find_port(&list, "keystation"), Some("Keystation 49"));
        assert_eq!(find_port(&list, "ort"), Some("Port 1"), "the first within");
        assert_eq!(find_port(&list, "Roland"), None);
        assert_eq!(find_port(&[], "x"), None);
    }

    #[test]
    fn the_cycle_goes_through_none_and_every_port() {
        let list = names(&["A synth", "B module"]);
        assert_eq!(next_choice(&list, None).as_deref(), Some("A synth"));
        assert_eq!(
            next_choice(&list, Some("A synth")).as_deref(),
            Some("B module")
        );
        assert_eq!(next_choice(&list, Some("B module")), None, "back to none");
        assert_eq!(
            next_choice(&list, Some("module")),
            None,
            "a pattern counts as its port"
        );
        assert_eq!(
            next_choice(&list, Some("gone")).as_deref(),
            None,
            "a choice no longer listed starts over at none"
        );
        assert_eq!(next_choice(&[], None), None, "no ports: always none");
    }

    #[test]
    fn repeated_names_are_numbered_in_the_systems_order() {
        let system = names(&["Loop", "Synth", "Loop", "Loop"]);
        assert_eq!(
            unique_names(&system),
            names(&["Loop", "Synth", "Loop #2", "Loop #3"])
        );
        assert_eq!(
            find_port(&unique_names(&system), "loop #2"),
            Some("Loop #2")
        );
    }

    #[test]
    fn long_names_are_cut() {
        assert_eq!(short_name("Short", 10), "Short");
        assert_eq!(
            short_name("Microsoft GS Wavetable Synth", 12),
            "Microsoft G…"
        );
    }
}
