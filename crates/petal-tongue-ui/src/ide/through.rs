// SPDX-License-Identifier: AGPL-3.0-or-later
//! Links cross the null.
//!
//! The seventeen primals sit on a ring. The center is empty, and that
//! empty is Gaia. Beardog and songbird stay the structural rim. The IDE
//! supplies the other two kinds of link: petalTongue is context, and the
//! biomeOS neural API is AI. Every primal ends with at least three links.
//! None of these added links is a spawn order.

/// Lowest degree a primal is allowed to wear.
pub const MIN_LINKS: usize = 3;

/// The contextual link. This is the window.
pub const CONTEXT: &str = "petaltongue";

/// The AI link. This is the biomeOS neural API.
pub const NEURAL: &str = "biomeos";

/// The seventeen primals on the ring. Spawn order is not this list.
pub const RING: &[&str] = &[
    "beardog",
    "songbird",
    "toadstool",
    "barracuda",
    "coralreef",
    "nestgate",
    "rhizocrypt",
    "loamspine",
    "sweetgrass",
    "squirrel",
    "skunkbat",
    "biomeos",
    "petaltongue",
    "sourdough",
    "swarmvine",
    "bingocube",
    "dromedary",
];

/// Structural `depends_on` pairs. The window adds context and AI on top.
pub const STRUCTURAL: &[(&str, &str)] = &[
    ("beardog", "songbird"),
    ("beardog", "toadstool"),
    ("songbird", "toadstool"),
    ("beardog", "barracuda"),
    ("songbird", "barracuda"),
    ("beardog", "coralreef"),
    ("songbird", "coralreef"),
    ("beardog", "nestgate"),
    ("songbird", "nestgate"),
    ("beardog", "squirrel"),
    ("songbird", "squirrel"),
    ("toadstool", "squirrel"),
    ("nestgate", "squirrel"),
    ("beardog", "rhizocrypt"),
    ("beardog", "loamspine"),
    ("rhizocrypt", "loamspine"),
    ("beardog", "sweetgrass"),
    ("loamspine", "sweetgrass"),
    ("beardog", "skunkbat"),
    ("songbird", "skunkbat"),
    ("beardog", "sourdough"),
    ("nestgate", "sourdough"),
    ("beardog", "swarmvine"),
    ("songbird", "swarmvine"),
    ("beardog", "bingocube"),
    ("songbird", "bingocube"),
    ("toadstool", "bingocube"),
    ("beardog", "dromedary"),
    ("biomeos", "petaltongue"),
];

/// One link between two primals.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub from: String,
    pub to: String,
    pub kind: &'static str,
}

/// Structural `depends_on` edges, plus context and AI until every primal
/// has [`MIN_LINKS`]. Gaia is not added. A primal is never linked to itself.
pub fn links(names: &[&str], structural: &[(&str, &str)]) -> Vec<Link> {
    let mut out = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for (from, to) in structural {
        if from == to || !names.contains(from) || !names.contains(to) {
            continue;
        }
        if seen.insert(pair(from, to)) {
            out.push(Link {
                from: (*from).to_string(),
                to: (*to).to_string(),
                kind: "depends_on",
            });
        }
    }
    for (kind, hub) in [("context", CONTEXT), ("ai", NEURAL)] {
        if !names.contains(&hub) {
            continue;
        }
        for name in names {
            if *name == hub || !seen.insert(pair(hub, name)) {
                continue;
            }
            out.push(Link {
                from: hub.to_string(),
                to: (*name).to_string(),
                kind,
            });
        }
    }
    out
}

/// Undirected degree of one primal in a seated link set.
pub fn degree(name: &str, seated: &[Link]) -> usize {
    seated
        .iter()
        .filter(|link| link.from == name || link.to == name)
        .count()
}

fn pair<'a>(a: &'a str, b: &'a str) -> (&'a str, &'a str) {
    if a <= b { (a, b) } else { (b, a) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_primal_has_three_links_and_the_center_stays_empty() {
        let seated = links(RING, STRUCTURAL);
        assert!(seated.iter().all(|link| link.from != "gaia" && link.to != "gaia"));
        assert!(seated.iter().all(|link| link.from != link.to));
        for name in RING {
            assert!(degree(name, &seated) >= MIN_LINKS, "{name}");
        }
        assert!(
            seated.iter().any(|link| link.kind == "context" && link.from == CONTEXT),
            "{seated:?}"
        );
        assert!(
            seated
                .iter()
                .any(|link| link.kind == "ai" && link.from == NEURAL && link.to == "dromedary"),
            "{seated:?}"
        );
        assert_eq!(degree("dromedary", &seated), 3);
        assert!(degree("petaltongue", &seated) > degree("beardog", &structural_only()));
    }

    fn structural_only() -> Vec<Link> {
        STRUCTURAL
            .iter()
            .copied()
            .map(|(from, to)| Link {
                from: from.to_string(),
                to: to.to_string(),
                kind: "depends_on",
            })
            .collect()
    }
}
