use cosmox_sdui::prelude::*;

pub fn document() -> UiDocument {
    UiDocument::v1(
        Column::new()
            .cross_axis_alignment(CrossAxisAlignment::Center)
            .child(
                Text::new("Anime library")
                    .style(TextStyle::Caption)
                    .text_align(TextAlign::Center),
            ),
    )
}
