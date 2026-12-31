use cosmox_sdui::prelude::*;

pub fn document() -> UiDocument {
    UiDocument::v1(
        Flex::column().align(Align::Center).child(
            Text::new("Anime library")
                .role(Typography::Caption)
                .text_align(TextAlign::Center),
        ),
    )
}
