use anyhow::Result;
use warpui::AppContext;
use warpui::text::graphemes::{next_grapheme_len, previous_grapheme_len};

use super::{DisplayMap, DisplayPoint};

pub fn left(
    map: &DisplayMap,
    mut point: DisplayPoint,
    app: &AppContext,
    stop_at_line_start: bool,
) -> Result<DisplayPoint> {
    if point.column() > 0 {
        let line = map.line(point.row(), app)?;
        let chars_after_cursor = line.chars().count().saturating_sub(point.column() as usize);
        let len = previous_grapheme_len(line.chars().rev().skip(chars_after_cursor)).max(1);
        *point.column_mut() -= (len as u32).min(point.column());
    } else if !stop_at_line_start && point.row() > 0 {
        *point.row_mut() -= 1;
        *point.column_mut() = map.line_len(point.row(), app)?;
    }
    Ok(point)
}

pub fn right(
    map: &DisplayMap,
    mut point: DisplayPoint,
    app: &AppContext,
    stop_at_line_end: bool,
) -> Result<DisplayPoint> {
    let max_column = map.line_len(point.row(), app).unwrap();
    if point.column() < max_column {
        let line = map.line(point.row(), app)?;
        let len = next_grapheme_len(line.chars().skip(point.column() as usize)).max(1);
        *point.column_mut() += (len as u32).min(max_column - point.column());
    } else if !stop_at_line_end && point.row() < map.max_point(app).row() {
        *point.row_mut() += 1;
        *point.column_mut() = 0;
    }
    Ok(point)
}
