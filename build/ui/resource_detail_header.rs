use cosmox_sdui::prelude::*;

pub fn document() -> UiDocument {
    UiDocument::v1(
        PageHeader::new(bind("/context/metadata/name"))
            .media(bind("/context/resource/cover_file_map_id"))
            .slot_node(
                "subtitle",
                Flex::row()
                    .gap(8.0)
                    .child(
                        Text::new(bind("/context/metadata/extend_json/anime:platform"))
                            .role(Typography::Body)
                            .style(UiStyle::new().color("on_surface_variant")),
                    )
                    .child(
                        Text::new(bind("/context/metadata/extend_json/anime:eps"))
                            .role(Typography::Body)
                            .style(UiStyle::new().color("on_surface_variant")),
                    )
                    .child(
                        Text::new(bind("/context/metadata/extend_json/anime:start_date"))
                            .role(Typography::Body)
                            .style(UiStyle::new().color("on_surface_variant")),
                    ),
            )
            .badge(bind("/context/metadata/extend_json/anime:rating"))
            .style(UiStyle::new().padding(bind("/context/layout/header_padding"))),
    )
}
