//! Interleave subscription changes, bridge answers, unsolicited grants and poses.
//! Camera changes can arrive even between two replies and must not consume either one.
use super::*;
use proptest::prelude::*;

#[derive(Default)]
struct Model {
	wanted: u8,
	granted: u8,
	waiting: usize,
}

proptest! {
	#![proptest_config(crate::proptest_config())]
	#[test]
	fn grants_and_renewals(events in prop::collection::vec((0..3usize, 0..4u8, 0..4u8), 1..128)) {
		let mut cameras: [Admission; 3] = Default::default();
		let mut model: [Model; 3] = Default::default();
		let mut renewals = Renewals::default();
		let mut cursor = 0;
		for (index, action, mask) in events {
			let expected = &mut model[index];
			match action {
				0 => {
					let changed = mask != expected.wanted;
					prop_assert_eq!(cameras[index].request(mask), changed);
					expected.wanted = mask;
					expected.waiting += usize::from(changed);
				}
				1 | 2 => {
					let reply = action == 1 && expected.waiting > 0;
					cameras[index].status(mask, reply);
					expected.granted = mask;
					expected.waiting -= usize::from(reply);
				}
				_ => {
					let next = (0..3).map(|offset| (cursor + offset) % 3).find(|&i| {
						let c = &model[i];
						c.waiting == 0 && c.wanted & !c.granted != 0
					});
					prop_assert_eq!(renewals.next(cameras.iter_mut()), next);
					if let Some(i) = next {
						model[i].waiting += 1;
						cursor = (i + 1) % 3;
					}
				}
			}
			for (camera, expected) in cameras.iter().zip(&model) {
				prop_assert_eq!(camera.requested(), expected.wanted);
				prop_assert_eq!(camera.granted(), expected.granted);
				prop_assert_eq!(camera.outstanding as usize, expected.waiting);
				if expected.waiting == 0 {
					let state = match (expected.wanted, expected.granted) {
						(0, _) => VideoState::Ok,
						(_, 0) => VideoState::Unavailable,
						(2 | 3, 1) => VideoState::SdFallback,
						_ => VideoState::Ok,
					};
					prop_assert_eq!(camera.state(), state);
				}
			}
		}
	}
}
