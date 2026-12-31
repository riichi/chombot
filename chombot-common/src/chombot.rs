use std::error::Error;
use std::fmt::{Display, Formatter};
use std::sync::Arc;

use riichi_hand::image::RgbaImage;
use riichi_hand::parser::{HandParseError, HandParser};
use riichi_hand::raster_renderer::fluffy_stuff_tile_sets::{
    BLACK_FLUFFY_STUFF_TILE_SET, RED_FLUFFY_STUFF_TILE_SET, YELLOW_FLUFFY_STUFF_TILE_SET,
};
use riichi_hand::raster_renderer::martin_persson_tile_sets::MARTIN_PERSSON_TILE_SET;
use riichi_hand::raster_renderer::{HandRenderError, RasterRenderer, RenderOptions, TileSet};

use crate::tournaments_watcher::cache::TournamentsCache;

#[derive(Debug)]
pub enum ChombotBaseError {
    HandParserError(HandParseError),
    HandRenderingError(HandRenderError),
}

impl From<HandParseError> for ChombotBaseError {
    fn from(e: HandParseError) -> Self {
        Self::HandParserError(e)
    }
}

impl From<HandRenderError> for ChombotBaseError {
    fn from(e: HandRenderError) -> Self {
        Self::HandRenderingError(e)
    }
}

impl Display for ChombotBaseError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::HandParserError(e) => write!(f, "Hand parse error: {e}"),
            Self::HandRenderingError(e) => write!(f, "Hand rendering error: {e}"),
        }
    }
}

impl Error for ChombotBaseError {
    fn cause(&self) -> Option<&dyn Error> {
        match self {
            Self::HandParserError(e) => Some(e),
            Self::HandRenderingError(e) => Some(e),
        }
    }
}

type ChombotResult<T> = Result<T, ChombotBaseError>;

pub enum TileStyle {
    Yellow,
    Red,
    Black,
    MartinPersson,
}

#[derive(Default)]
pub struct ChombotBase {
    tournaments: Arc<TournamentsCache>,
}

impl ChombotBase {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub const fn tournaments(&self) -> &Arc<TournamentsCache> {
        &self.tournaments
    }

    pub fn render_hand(hand: &str, tile_style: &TileStyle) -> ChombotResult<RgbaImage> {
        let tile_set: Box<dyn TileSet> = match tile_style {
            TileStyle::Yellow => Box::new(&*YELLOW_FLUFFY_STUFF_TILE_SET),
            TileStyle::Red => Box::new(&*RED_FLUFFY_STUFF_TILE_SET),
            TileStyle::Black => Box::new(&*BLACK_FLUFFY_STUFF_TILE_SET),
            TileStyle::MartinPersson => Box::new(&*MARTIN_PERSSON_TILE_SET),
        };

        let hand = HandParser::parse(hand).or_else(|err| {
            // The parser accepts '?' as a face-down tile, even inside a run like 1?3m.
            let recovered = hand.replace(|c: char| !"0123456789mpszESWNwgr?*'_".contains(c), "?");
            HandParser::parse(&recovered).map_err(|_| err)
        })?;
        Ok(RasterRenderer::render(
            &hand,
            &tile_set,
            RenderOptions::default(),
        )?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unexpected_symbols_render_as_placeholders() {
        for (input, expected) in [
            ("1x3m_E💥S", "1?3m_E?S"),
            ("!2p", "?2p"),
            ("123s#", "123s?"),
        ] {
            let render = |hand| ChombotBase::render_hand(hand, &TileStyle::Yellow).unwrap();
            assert_eq!(render(input), render(expected));
        }
    }

    #[test]
    fn invalid_tile_values_are_still_errors() {
        assert!(matches!(
            ChombotBase::render_hand("8z", &TileStyle::Yellow),
            Err(ChombotBaseError::HandParserError(_))
        ));
    }
}
