use cosmox_sdui::prelude::*;

pub fn document() -> UiDocument {
    UiDocument::v1(
        Column::new()
            .padding(bind("/context/layout/header_padding"))
            .spacing(8.0)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .child(
                Image::new(bind("/context/resource/cover_file_map_id"))
                    .width(100.0)
                    .height(133.0)
                    .fit(ImageFit::Cover),
            )
            .child(
                Text::new(bind("/context/resource/name"))
                    .style(TextStyle::Headline)
                    .max_lines(2),
            )
            .child(
                Text::new(bind("/context/metadata/extend_json/anime:rating"))
                    .style(TextStyle::Label),
            )
            .child(
                Text::new(bind("/context/resource/description"))
                    .style(TextStyle::Caption)
                    .max_lines(3),
            ),
    )
}
