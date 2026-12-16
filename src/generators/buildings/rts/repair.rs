//! Repair Bay (RTS Base, R4). Placeholder: builds the Barracks until its own
//! template lands.

use super::site::Site;

pub fn build(s: &mut Site) {
    super::barracks::build(s);
}
