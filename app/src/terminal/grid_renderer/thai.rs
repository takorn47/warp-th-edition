//! Rendering of Thai cells.
//!
//! Thai vowels and tone marks have to be positioned by the text shaper, and SARA AM is drawn partly
//! over the preceding consonant even though it occupies a grid cell of its own.

use warp_terminal::model::cell::Cell;
use warpui::PaintContext;
use warpui::color::ColorU;
use warpui::fonts::{FamilyId, FontId, Properties};
use warpui::geometry::vector::{Vector2F, vec2f};

use super::cell_glyph_cache::{CellGlyphCache, GlyphCluster};

const SARA_AM: char = '\u{0E33}';

/// The widest advance, in cells, a Thai glyph may have before it is scaled down. Wide consonants
/// such as YO YING have large side bearings, so they can exceed the cell without touching their
/// neighbors.
const MAX_ADVANCE_IN_CELLS: f32 = 1.3;

/// The cells on either side of a cell in the same row.
#[derive(Clone, Copy, Default)]
pub(super) struct CellNeighbors<'a> {
    pub previous: Option<&'a Cell>,
    pub next: Option<&'a Cell>,
}

fn is_consonant(c: char) -> bool {
    matches!(c, '\u{0E01}'..='\u{0E2E}')
}

/// The text to shape for a cell, and which of the resulting clusters belongs to the cell.
#[derive(Debug, PartialEq)]
struct ShapingInput {
    text: String,
    cluster_index: usize,
    cluster_count: usize,
}

impl ShapingInput {
    fn standalone(cell: &Cell) -> Self {
        Self {
            text: cell.content_for_display().to_string(),
            cluster_index: 0,
            cluster_count: 1,
        }
    }

    fn new(cell: &Cell, neighbors: CellNeighbors) -> Self {
        let joined = |consonant: &Cell, sara_am: &Cell, cluster_index| Self {
            text: format!(
                "{}{}",
                consonant.content_for_display(),
                sara_am.content_for_display()
            ),
            cluster_index,
            cluster_count: 2,
        };

        match (neighbors.previous, neighbors.next) {
            (Some(previous), _) if cell.c == SARA_AM && is_consonant(previous.c) => {
                joined(previous, cell, 1)
            }
            (_, Some(next)) if is_consonant(cell.c) && next.c == SARA_AM => joined(cell, next, 0),
            _ => Self::standalone(cell),
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_thai_cell(
    cell: &Cell,
    neighbors: CellNeighbors,
    font_id: FontId,
    font_family: FamilyId,
    font_size: f32,
    properties: Properties,
    cell_width: f32,
    origin: Vector2F,
    color: ColorU,
    glyphs: &mut CellGlyphCache,
    ctx: &mut PaintContext,
) {
    let mut clusters_for = |input: &ShapingInput| {
        glyphs.clusters_for_string(
            &input.text,
            font_id,
            font_family,
            font_size,
            properties,
            ctx,
        )
    };

    let mut input = ShapingInput::new(cell, neighbors);
    let mut clusters = clusters_for(&input);
    if clusters.len() != input.cluster_count {
        input = ShapingInput::standalone(cell);
        clusters = clusters_for(&input);
    }

    let Some(cluster) = clusters.get(input.cluster_index) else {
        return;
    };
    let (scale, left) = fit_to_cell(cluster, font_size, cell_width);
    draw_cluster(
        cluster,
        origin + vec2f(left, 0.),
        font_size * scale,
        color,
        ctx,
    );
}

/// Returns the scale and left offset which center a cluster within a cell.
fn fit_to_cell(cluster: &GlyphCluster, font_size: f32, cell_width: f32) -> (f32, f32) {
    let advance = cluster.advance * font_size;
    if advance <= 0. {
        return (1., 0.);
    }
    let scale = (cell_width * MAX_ADVANCE_IN_CELLS / advance).min(1.);
    (scale, (cell_width - advance * scale) / 2.)
}

pub(super) fn draw_cluster(
    cluster: &GlyphCluster,
    origin: Vector2F,
    font_size: f32,
    color: ColorU,
    ctx: &mut PaintContext,
) {
    for glyph in &cluster.glyphs {
        ctx.scene.draw_glyph(
            origin + glyph.offset * font_size,
            glyph.id,
            glyph.font_id,
            font_size,
            color,
        );
    }
}

#[cfg(test)]
#[path = "thai_tests.rs"]
mod tests;
