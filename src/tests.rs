use report::fixture::{Composed, LOCATIONS, held_to_its_words};
use report::{Regulations, Tally};

use crate::InformationTechnologyAct;

#[test]
fn it_names_each_requirement_once_cites_it_and_judges_nothing() {
    held_to_its_words(
        &Regulations::default()
            .with(Box::new(InformationTechnologyAct))
            .expect("held"),
    );
}

#[test]
fn it_probes_the_four_exposures_and_the_wire_each_cited_in_section_69() {
    let composed = Composed::of(LOCATIONS);
    let probed = composed.probed_with(&InformationTechnologyAct);
    assert!(probed.title().contains("section 69"), "{}", probed.title());
    assert!(
        probed
            .rows()
            .all(|row| row.citation.starts_with("Section 69"))
    );
    assert_eq!(
        probed.tally(),
        Tally {
            evidence: 3,
            gap: 2,
            not_applicable: 0
        }
    );
}
