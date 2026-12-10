#![forbid(unsafe_code)]
//! India's Information Technology Act, 2000, as amended in 2008: section 69
//! and the Information Technology (Procedure and Safeguards for
//! Interception, Monitoring and Decryption of Information) Rules, 2009
//! (ADR-0072, amendment 2026-12-09).
//!
//! The government may direct an agency to intercept, monitor or decrypt
//! any information generated, transmitted, received or stored in any
//! computer resource (section 69(1)); the subscriber, the intermediary or
//! whoever is in charge of the computer resource gives every facility and
//! technical assistance to reach it, to intercept, monitor or decrypt it,
//! and to provide what is stored (section 69(3)(a) to (c)), on pain of up
//! to seven years' imprisonment (section 69(4)); a holder of the key
//! discloses it or decrypts (rule 17), and keeps what was intercepted
//! secret (rule 25). The Act reaches conduct outside India that involves a
//! computer in India, whoever does it (section 75). CERT-In's directions of
//! 2022-04-28 under section 70B(6) ask every system's logs kept 180 days,
//! and section 20 of the Telecommunications Act, 2023, in force since
//! 2024-06-26, lets messages be intercepted or disclosed in intelligible
//! form. The texts were read on a mirror; the official one was not reached.
//!
//! Its duties fall on whoever is in charge of a computer resource, which an
//! installation in India is; what the Quest probes is the installation's
//! exposure, through xmip-core-report-exposure's four exposure requirements, each
//! cited here, and the wire.

use report::encryption_in_transit::EncryptionInTransit;
use report::{Regulation, Requirement};
use report_exposure::{Exposure, Reach};

/// The Information Technology Act, section 69.
#[derive(Clone, Copy, Debug)]
pub struct InformationTechnologyAct;

const REQUIREMENTS: &[&dyn Requirement] = &[
    &Exposure {
        reach: Reach::Kept,
        citation: "Section 69(1) and (3)(c); section 75",
    },
    &Exposure {
        reach: Reach::Keys,
        citation: "Section 69(1) and (3)(b); rule 17 of the 2009 Rules",
    },
    &Exposure {
        reach: Reach::Sent,
        citation: "Section 69(1) and (3)(a)",
    },
    &Exposure {
        reach: Reach::Unasked,
        citation: "Section 69(3); rule 25 of the 2009 Rules",
    },
    &EncryptionInTransit {
        citation: "Section 69(1) and (3)(b)",
    },
];

impl Regulation for InformationTechnologyAct {
    fn name(&self) -> &'static str {
        "IT Act"
    }

    fn title(&self) -> &'static str {
        "India's Information Technology Act, 2000, section 69, with the Information Technology \
         (Procedure and Safeguards for Interception, Monitoring and Decryption of Information) \
         Rules, 2009"
    }

    fn requirements(&self) -> &[&dyn Requirement] {
        REQUIREMENTS
    }
}

#[cfg(test)]
mod tests;
