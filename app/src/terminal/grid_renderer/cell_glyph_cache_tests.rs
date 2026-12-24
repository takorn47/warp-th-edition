use warpui::fonts::FontId;
use warpui::geometry::vector::vec2f;
use warpui::text_layout::{Glyph, Line, Run};

use super::glyph_clusters;

const FONT_SIZE: f32 = 10.;

fn line(glyphs: &[(u32, f32, f32, f32)]) -> Line {
    let mut line = Line::empty(FONT_SIZE, 1.2, 0);
    line.runs = vec![Run {
        font_id: FontId(0),
        glyphs: glyphs
            .iter()
            .map(|&(id, x, y, width)| Glyph {
                id,
                position_along_baseline: vec2f(x, y),
                index: 0,
                width,
            })
            .collect(),
        styles: Default::default(),
        width: 0.,
    }];
    line
}

#[test]
fn stacked_marks_share_the_cluster_of_their_base() {
    let clusters = glyph_clusters(&line(&[(1, 0., 0., 6.), (2, 6., 0., 0.), (3, 5., -2., 0.)]));

    assert_eq!(clusters.len(), 1);
    assert_eq!(clusters[0].advance, 0.6);
    let glyphs = clusters[0]
        .glyphs
        .iter()
        .map(|glyph| (glyph.id, glyph.offset))
        .collect::<Vec<_>>();
    assert_eq!(
        glyphs,
        [
            (1, vec2f(0., 0.)),
            (2, vec2f(0.6, 0.)),
            (3, vec2f(0.5, -0.2))
        ]
    );
}

#[test]
fn each_base_starts_a_cluster_with_relative_offsets() {
    let clusters = glyph_clusters(&line(&[(1, 0., 0., 6.), (2, 6., 0., 0.), (3, 6., 0., 4.)]));

    assert_eq!(clusters.len(), 2);
    assert_eq!(clusters[0].glyphs.len(), 2);
    assert_eq!(clusters[1].glyphs.len(), 1);
    assert_eq!(clusters[1].glyphs[0].offset, vec2f(0., 0.));
    assert_eq!(clusters[1].advance, 0.4);
}

#[test]
fn leading_marks_attach_to_the_first_base() {
    let clusters = glyph_clusters(&line(&[(1, 2., 0., 0.), (2, 3., 0., 4.)]));

    assert_eq!(clusters.len(), 1);
    assert_eq!(clusters[0].glyphs[0].offset, vec2f(-0.1, 0.));
    assert_eq!(clusters[0].glyphs[1].offset, vec2f(0., 0.));
}
