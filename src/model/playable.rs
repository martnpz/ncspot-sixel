use chrono::{DateTime, Utc};
use rspotify::model::PlayableItem;

use crate::library::Library;
use crate::model::album::Album;
use crate::model::artist::Artist;
use crate::model::track::Track;
use crate::queue::Queue;
use crate::traits::{ListItem, ViewExt};
use crate::utils::ms_to_hms;
use std::fmt;
use std::sync::Arc;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "type")]
pub enum Playable {
    Track(Track),
}

/// Sort a list of playables in place. Non-track items keep their position
/// relative to each other.
pub fn sort_playables(
    playables: &mut [Playable],
    key: &crate::command::SortKey,
    direction: &crate::command::SortDirection,
) {
    use crate::command::{SortDirection, SortKey};
    use std::cmp::Ordering;

    fn compare_artists(a: &[String], b: &[String]) -> Ordering {
        let sanitize_artists_name = |x: &[String]| -> Vec<String> {
            x.iter()
                .map(|x| {
                    x.to_lowercase()
                        .split(' ')
                        .skip_while(|x| x == &"the")
                        .collect()
                })
                .collect()
        };

        let a = sanitize_artists_name(a);
        let b = sanitize_artists_name(b);

        a.cmp(&b)
    }

    fn compare_album(a: &Track, b: &Track) -> Ordering {
        a.album
            .as_ref()
            .map(|x| x.to_lowercase())
            .cmp(&b.album.as_ref().map(|x| x.to_lowercase()))
            .then_with(|| a.disc_number.cmp(&b.disc_number))
            .then_with(|| a.track_number.cmp(&b.track_number))
    }

    playables.sort_by(|a, b| match (a.track(), b.track()) {
        (Some(a), Some(b)) => {
            let (a, b) = match *direction {
                SortDirection::Ascending => (a, b),
                SortDirection::Descending => (b, a),
            };
            match *key {
                SortKey::Title => a.title.to_lowercase().cmp(&b.title.to_lowercase()),
                SortKey::Duration => a.duration.cmp(&b.duration),
                SortKey::Album => compare_album(&a, &b),
                SortKey::Added => a.added_at.cmp(&b.added_at),
                SortKey::Artist => {
                    compare_artists(&a.artists, &b.artists).then_with(|| compare_album(&a, &b))
                }
            }
        }
        _ => Ordering::Equal,
    })
}

impl Playable {
    pub fn format(playable: &Self, formatting: &str, library: &Library) -> String {
        formatting
            .replace(
                "%artists",
                if let Some(artists) = playable.artists() {
                    artists
                        .iter()
                        .map(|artist| artist.clone().name)
                        .collect::<Vec<String>>()
                        .join(", ")
                } else {
                    String::new()
                }
                .as_str(),
            )
            .replace(
                "%artist",
                if let Some(artists) = playable.artists() {
                    artists
                        .first()
                        .map_or(String::from(""), |artist| artist.name.clone())
                } else {
                    String::new()
                }
                .as_str(),
            )
            .replace(
                "%title",
                match playable {
                    Self::Track(track) => track.title.as_str(),
                },
            )
            .replace(
                "%album",
                match playable {
                    Self::Track(track) => track.album.as_deref().unwrap_or_default(),
                },
            )
            .replace(
                "%saved",
                if library.is_saved_track(playable) {
                    library.cfg.icon(crate::config::IconKind::Saved)
                } else {
                    String::new()
                }
                .as_str(),
            )
            .replace("%duration", playable.duration_str().as_str())
    }

    pub fn id(&self) -> Option<String> {
        match self {
            Self::Track(track) => track.id.clone(),
        }
    }

    pub fn uri(&self) -> String {
        match self {
            Self::Track(track) => track.uri.clone(),
        }
    }

    pub fn cover_url(&self) -> Option<String> {
        match self {
            Self::Track(track) => track.cover_url.clone(),
        }
    }

    pub fn duration(&self) -> u32 {
        match self {
            Self::Track(track) => track.duration,
        }
    }

    pub fn list_index(&self) -> usize {
        match self {
            Self::Track(track) => track.list_index,
        }
    }

    pub fn set_list_index(&mut self, index: usize) {
        match self {
            Self::Track(track) => track.list_index = index,
        }
    }

    pub fn set_added_at(&mut self, added_at: Option<DateTime<Utc>>) {
        match self {
            Self::Track(track) => track.added_at = added_at,
        }
    }

    pub fn duration_str(&self) -> String {
        ms_to_hms(self.duration())
    }

    pub fn as_listitem(&self) -> Box<dyn ListItem> {
        match self {
            Self::Track(track) => track.as_listitem(),
        }
    }

    pub fn is_suggested(&self) -> bool {
        match self {
            Self::Track(track) => track.is_suggested,
        }
    }
}

impl From<&PlayableItem> for Playable {
    fn from(item: &PlayableItem) -> Self {
        match item {
            PlayableItem::Track(track) => Self::Track(track.into()),
            PlayableItem::Episode(_) => panic!("Podcast episodes are not supported"),
            PlayableItem::Unknown(value) => panic!("Unknown playable item {value:?}"),
        }
    }
}

impl From<&Playable> for Option<rspotify::prelude::PlayableId<'_>> {
    fn from(p: &Playable) -> Self {
        match p {
            Playable::Track(t) => t
                .id
                .clone()
                .and_then(|id| rspotify::model::TrackId::from_id(id).ok())
                .map(rspotify::prelude::PlayableId::Track),
        }
    }
}

impl fmt::Display for Playable {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Track(track) => track.fmt(f),
        }
    }
}

impl ListItem for Playable {
    fn is_playable(&self) -> bool {
        self.as_listitem().is_playable()
    }

    fn is_playing(&self, queue: &Queue) -> bool {
        self.as_listitem().is_playing(queue)
    }

    fn display_left(&self, library: &Library) -> String {
        self.as_listitem().display_left(library)
    }

    fn display_center(&self, library: &Library) -> String {
        self.as_listitem().display_center(library)
    }

    fn display_right(&self, library: &Library) -> String {
        self.as_listitem().display_right(library)
    }

    fn play(&mut self, queue: &Queue) {
        self.as_listitem().play(queue)
    }

    fn play_next(&mut self, queue: &Queue) {
        self.as_listitem().play_next(queue)
    }

    fn queue(&mut self, queue: &Queue) {
        self.as_listitem().queue(queue)
    }

    fn toggle_saved(&mut self, library: &Library) {
        self.as_listitem().toggle_saved(library)
    }

    fn save(&mut self, library: &Library) {
        self.as_listitem().save(library)
    }

    fn unsave(&mut self, library: &Library) {
        self.as_listitem().unsave(library)
    }

    fn open(&self, queue: Arc<Queue>, library: Arc<Library>) -> Option<Box<dyn ViewExt>> {
        self.as_listitem().open(queue, library)
    }

    fn share_url(&self) -> Option<String> {
        self.as_listitem().share_url()
    }

    fn album(&self, queue: &Queue) -> Option<Album> {
        self.as_listitem().album(queue)
    }

    fn artists(&self) -> Option<Vec<Artist>> {
        self.as_listitem().artists()
    }

    fn track(&self) -> Option<Track> {
        self.as_listitem().track()
    }

    fn as_listitem(&self) -> Box<dyn ListItem> {
        self.as_listitem()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_track_playable_deserializes_and_roundtrips_cbor() {
        let legacy = serde_json::json!({
            "type": "Track",
            "id": "test",
            "uri": "spotify:track:test",
            "title": "Legacy track",
            "track_number": 1,
            "disc_number": 1,
            "duration": 1000,
            "artists": [],
            "artist_ids": [],
            "album_artists": [],
            "url": "",
            "list_index": 0,
            "is_local": false
        });
        let playable: Playable = serde_json::from_value(legacy).unwrap();
        let Playable::Track(track) = &playable;
        assert_eq!(track.title, "Legacy track");

        let mut bytes = Vec::new();
        ciborium::into_writer(&playable, &mut bytes).unwrap();
        let decoded: Playable = ciborium::from_reader(bytes.as_slice()).unwrap();
        let Playable::Track(decoded) = decoded;
        assert_eq!(decoded.title, "Legacy track");

        let serialized = serde_json::to_value(&playable).unwrap();
        assert_eq!(serialized["type"], "Track");
    }
}
