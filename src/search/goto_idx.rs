use crate::*;

pub fn search_item_idx<'i, I>(
    idx: usize,
    lines: I,
    start: usize,
) -> Vec<Found>
where
    I: IntoIterator<Item = &'i Line>,
{
    for (line_idx, line) in lines.into_iter().enumerate().skip(start) {
        if line.item_idx == idx && !line.content.strings.is_empty() {
            let end_byte_in_string = line.content.strings[0].unstyled.len();
            return vec![Found {
                line_idx,
                trange: TRange {
                    string_idx: 0,
                    start_byte_in_string: 0,
                    end_byte_in_string,
                },
                continued: None,
            }];
        }
    }
    vec![]
}
