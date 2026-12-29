use std::future::Future;
use std::pin::pin;
use std::task::{Context, Waker};

use super::*;
use crate::wire;

const COARSE: u32 = 64;
const FINE: u32 = 256;

fn stream() -> (moq_net::broadcast::Producer, Stream) {
	let mut broadcast = moq_net::broadcast::Info::new().produce();
	let options = Options {
		hz: NonZeroU16::new(10).unwrap(),
		coarse_points: NonZeroU32::new(COARSE).unwrap(),
		fine_points: NonZeroU32::new(FINE).unwrap(),
	};
	let stream = Stream::new(&mut broadcast, options).unwrap();
	(broadcast, stream)
}

async fn subscribe(broadcast: &moq_net::broadcast::Producer, name: &str) -> track::Subscriber {
	broadcast.consume().track(name).unwrap().subscribe(None).await.unwrap()
}

/// Whether `future` is still waiting.
fn parked(future: std::pin::Pin<&mut impl Future>) -> bool {
	future.poll(&mut Context::from_waker(Waker::noop())).is_pending()
}

/// The tracks holding any group, and where each one's latest starts.
fn published(tracks: &[track::Producer]) -> Vec<(String, u64)> {
	let latest = |track: &track::Producer| Some((track.name().to_string(), track.largest()?.group));
	tracks.iter().filter_map(latest).collect()
}

#[tokio::test(start_paused = true)]
async fn sleeps_until_any_tile_is_watched() {
	let (broadcast, mut stream) = stream();
	for name in ["tile/0/0/coarse", "tile/3/3/fine", "tile/0/0/coarse"] {
		let mut wanted = Box::pin(stream.demand.wait());
		assert!(parked(wanted.as_mut()), "awake for nobody");
		assert!(parked(wanted.as_mut()), "a second poll woke it");
		let viewer = subscribe(&broadcast, name).await;
		wanted.await.unwrap();
		assert!(!parked(pin!(stream.demand.wait())), "asleep while {name} is watched");
		drop(viewer);
	}
}

/// The manifest alone is no reason to compute points.
#[tokio::test(start_paused = true)]
async fn reading_the_manifest_does_not_wake_it() {
	let (broadcast, mut stream) = stream();
	let track = broadcast.consume().track("manifest").unwrap();
	let mut manifest = moq_json::snapshot::Consumer::<serde_json::Value>::new(track, Default::default());
	let value = manifest.next().await.unwrap().expect("published up front").value;
	assert_eq!(value["targetHz"], 10);
	assert_eq!(value["tiles"][0]["lods"]["fine"]["maxPoints"], FINE);
	assert!(parked(pin!(stream.demand.wait())));
}

/// The whole loop: only the watched track gets frames, each a group of its own, and everything
/// stops once the viewer leaves.
#[tokio::test(start_paused = true)]
async fn publishes_only_what_is_watched() {
	let (broadcast, stream) = stream();
	let tracks: Vec<_> = stream.layers.iter().map(|layer| layer.track.clone()).collect();
	let running = tokio::spawn(stream.run());

	clock::sleep(Duration::from_secs(60)).await;
	assert_eq!(published(&tracks), [], "published for nobody");

	let mut viewer = subscribe(&broadcast, "tile/2/1/fine").await;
	let mut last = 0;
	for _ in 0..5 {
		let mut group = viewer.newest_group().await.unwrap().expect("the track is open");
		let frame = group.read_frame().await.unwrap().expect("one frame");
		assert!(
			group.read_frame().await.unwrap().is_none(),
			"a second frame in the group"
		);
		assert_eq!(frame.payload.len(), wire::HEADER_LEN + FINE as usize * wire::RECORD_LEN);
		let timestamp = u64::from_le_bytes(frame.payload[8..16].try_into().unwrap());
		assert_eq!(u128::from(timestamp), frame.timestamp.as_micros().unwrap());
		assert!(timestamp > last);
		last = timestamp;
	}
	drop(viewer);

	clock::sleep(Duration::from_secs(1)).await;
	let settled = published(&tracks);
	assert_eq!(settled.len(), 1);
	assert_eq!(settled[0].0, "tile/2/1/fine");
	clock::sleep(Duration::from_secs(60)).await;
	assert_eq!(published(&tracks), settled, "published after the viewer left");
	assert!(!running.is_finished());
}

#[tokio::test(start_paused = true)]
async fn an_absurd_budget_is_refused() {
	let mut broadcast = moq_net::broadcast::Info::new().produce();
	let options = Options {
		hz: NonZeroU16::MIN,
		coarse_points: NonZeroU32::MIN,
		fine_points: NonZeroU32::MAX,
	};
	assert!(Stream::new(&mut broadcast, options).is_err());
}
