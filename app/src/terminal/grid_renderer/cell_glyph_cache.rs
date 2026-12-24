//! This module defines CellGlyphCache, a struct which manages the caching of glyph values for cells
//! when rendering Grids within Warp.
use std::collections::HashMap;
use std::rc::Rc;

use warpui::PaintContext;
use warpui::elements::DEFAULT_LINE_HEIGHT_RATIO;
use warpui::fonts::{Cache as FontCache, FamilyId, FontId, GlyphId, Properties};
use warpui::geometry::vector::Vector2F;
use warpui::platform::LineStyle;
use warpui::text_layout::{DEFAULT_TOP_BOTTOM_RATIO, Line, StyleAndFont};

/// A glyph placed relative to the pen position of its cluster's base glyph.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ClusterGlyph {
    pub id: GlyphId,
    pub font_id: FontId,
    /// Offset in em units, so that it is independent of the font size.
    pub offset: Vector2F,
}

/// A base glyph along with the zero-advance marks attached to it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct GlyphCluster {
    pub glyphs: Vec<ClusterGlyph>,
    /// Horizontal advance in em units.
    pub advance: f32,
}

/// Stores cached glyph values for characters/strings. Note that we normally only need to look up
/// characters - we only look up strings in the case of zerowidth characters (which act as modifiers
/// to the first character e.g. emoji variant selectors) and of scripts that need shaping. We have 2
/// separate caches internally for performance reasons (avoid allocating strings when we don't need
/// to!).
#[derive(Default)]
pub struct CellGlyphCache {
    glyph_cache: HashMap<(char, FontId), Option<(GlyphId, FontId)>>,
    cluster_cache: HashMap<(String, FontId), Rc<[GlyphCluster]>>,
}

impl CellGlyphCache {
    pub(super) fn glyph_for_char(
        &mut self,
        char: char,
        font_id: FontId,
        font_cache: &FontCache,
    ) -> Option<(GlyphId, FontId)> {
        *self
            .glyph_cache
            .entry((char, font_id))
            .or_insert_with(|| font_cache.glyph_for_char(font_id, char, true))
    }

    /// Shapes `string` and returns its glyphs, grouped by the base glyph they belong to.
    pub(super) fn clusters_for_string(
        &mut self,
        string: &str,
        font_id: FontId,
        font_family: FamilyId,
        font_size: f32,
        properties: Properties,
        ctx: &mut PaintContext,
    ) -> Rc<[GlyphCluster]> {
        self.cluster_cache
            .entry((string.to_owned(), font_id))
            .or_insert_with(|| {
                let line = ctx.text_layout_cache.layout_line(
                    string,
                    LineStyle {
                        font_size,
                        // Note that we DO NOT paint the `Line` in this particular instance. As such,
                        // the line height ratio and baseline ratio are both NOT used. Hence, we arbitrarily
                        // set them to the default values.
                        line_height_ratio: DEFAULT_LINE_HEIGHT_RATIO,
                        baseline_ratio: DEFAULT_TOP_BOTTOM_RATIO,
                        fixed_width_tab_size: None,
                    },
                    &[(
                        (0..string.chars().count()),
                        StyleAndFont {
                            font_family,
                            properties,
                            style: Default::default(),
                        },
                    )],
                    f32::MAX,
                    Default::default(),
                    &ctx.font_cache.text_layout_system(),
                );
                glyph_clusters(&line).into()
            })
            .clone()
    }
}

/// Groups the glyphs of a line by base glyph. Marks that precede the first base glyph are attached
/// to it.
fn glyph_clusters(line: &Line) -> Vec<GlyphCluster> {
    let mut clusters: Vec<GlyphCluster> = Vec::new();
    let mut base_x = 0.;
    let mut has_base = false;

    for run in &line.runs {
        for glyph in &run.glyphs {
            let is_base = glyph.width > 0.;
            if clusters.is_empty() || (is_base && has_base) {
                clusters.push(GlyphCluster {
                    glyphs: Vec::new(),
                    advance: 0.,
                });
                has_base = false;
                base_x = glyph.position_along_baseline.x();
            }
            let Some(cluster) = clusters.last_mut() else {
                continue;
            };
            if is_base {
                let new_base_x = glyph.position_along_baseline.x();
                let shift = (new_base_x - base_x) / line.font_size;
                for mark in &mut cluster.glyphs {
                    mark.offset.set_x(mark.offset.x() - shift);
                }
                base_x = new_base_x;
                has_base = true;
                cluster.advance = glyph.width / line.font_size;
            }
            let offset = Vector2F::new(
                glyph.position_along_baseline.x() - base_x,
                glyph.position_along_baseline.y(),
            );
            cluster.glyphs.push(ClusterGlyph {
                id: glyph.id,
                font_id: run.font_id,
                offset: offset / line.font_size,
            });
        }
    }

    clusters
}

#[cfg(test)]
#[path = "cell_glyph_cache_tests.rs"]
mod tests;
