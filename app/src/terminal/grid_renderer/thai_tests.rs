use warp_terminal::model::cell::Cell;

use super::{CellNeighbors, GlyphCluster, ShapingInput, fit_to_cell};

fn cell(text: &str) -> Cell {
    let mut chars = text.chars();
    let mut cell = Cell::default();
    cell.c = chars.next().expect("cell text must not be empty");
    for c in chars {
        assert!(cell.push_zerowidth(c, /* log_long_grapheme_warnings */ true));
    }
    cell
}

fn cluster(advance: f32) -> GlyphCluster {
    GlyphCluster {
        glyphs: Vec::new(),
        advance,
    }
}

#[test]
fn sara_am_is_shaped_with_the_preceding_consonant() {
    let (consonant, sara_am) = (cell("น้"), cell("ำ"));

    let consonant_input = ShapingInput::new(
        &consonant,
        CellNeighbors {
            previous: None,
            next: Some(&sara_am),
        },
    );
    let sara_am_input = ShapingInput::new(
        &sara_am,
        CellNeighbors {
            previous: Some(&consonant),
            next: None,
        },
    );

    for (input, cluster_index) in [(consonant_input, 0), (sara_am_input, 1)] {
        assert_eq!(
            input,
            ShapingInput {
                text: "น้ำ".to_owned(),
                cluster_index,
                cluster_count: 2,
            }
        );
    }
}

#[test]
fn other_neighbors_are_not_joined() {
    let (latin, vowel, consonant, sara_am) = (cell("a"), cell("า"), cell("พี่"), cell("ำ"));

    let input = ShapingInput::new(
        &consonant,
        CellNeighbors {
            previous: Some(&latin),
            next: Some(&vowel),
        },
    );
    assert_eq!(input, ShapingInput::standalone(&consonant));
    assert_eq!(input.text, "พี่");

    let input = ShapingInput::new(
        &sara_am,
        CellNeighbors {
            previous: Some(&latin),
            next: None,
        },
    );
    assert_eq!(input, ShapingInput::standalone(&sara_am));
}

#[test]
fn clusters_are_centered_and_only_shrunk_when_too_wide() {
    let (scale, left) = fit_to_cell(&cluster(0.5), 10., 6.);
    assert_eq!((scale, left), (1., 0.5));

    let (scale, left) = fit_to_cell(&cluster(1.), 10., 5.);
    assert!((scale - 0.65).abs() < 1e-5);
    assert!((left - -0.75).abs() < 1e-5);
}
