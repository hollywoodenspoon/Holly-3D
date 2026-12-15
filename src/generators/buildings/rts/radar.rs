//! Radar / Comms Centre (RTS Base, R2). Placeholder: builds the Barracks until its own
//! template lands.

use super::site::Site;

pub fn build(s: &mut Site) {
    super::barracks::build(s);
}
