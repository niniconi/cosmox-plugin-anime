use cosmox_sdui::prelude::*;
use serde_json::json;

pub fn document() -> UiDocument {
    UiDocument::v1(
        Tabs::new(["Overview", "Episodes", "Cast"])
            .child(overview())
            .child(episodes())
            .child(cast()),
    )
}

fn overview() -> UiNode {
    Column::new()
        .padding(bind("/context/layout/content_padding"))
        .spacing(16.0)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .child(
            Section::new()
                .title("Plot Summary")
                .child(Text::new(bind("/context/metadata/description")).style(TextStyle::Body)),
        )
        .child(
            Section::new()
                .title("Details")
                .child(KeyValue::new(
                    "Rating",
                    bind("/context/metadata/extend_json/anime:rating"),
                ))
                .child(KeyValue::new(
                    "Status",
                    bind("/context/metadata/extend_json/anime:status"),
                ))
                .child(KeyValue::new(
                    "Episodes",
                    bind("/context/metadata/extend_json/anime:eps"),
                ))
                .child(KeyValue::new(
                    "Start Date",
                    bind("/context/metadata/extend_json/anime:start_date"),
                )),
        )
        .child(tag_section("Genres", "anime:genres"))
        .child(tag_section("Studios", "anime:studios"))
        .child(
            List::new(bind("/context/metadata/children"))
                .filter("name", "Staff")
                .padding(0.0)
                .spacing(12.0)
                .empty_text(bind("/context/labels/unnamed"))
                .template(
                    Section::new().title(bind("/item/name")).child(
                        List::new(bind("/item/children"))
                            .padding(0.0)
                            .spacing(8.0)
                            .empty_text(bind("/context/labels/unnamed"))
                            .template(
                                Section::new().title(bind("/item/name")).child(
                                    List::new(bind("/item/extend_json/anime-staff:career"))
                                        .padding(0.0)
                                        .spacing(4.0)
                                        .template(
                                            Text::new(bind("/item")).style(TextStyle::Caption),
                                        ),
                                ),
                            ),
                    ),
                ),
        )
        .into()
}

fn tag_section(title: &str, field: &str) -> UiNode {
    Section::new()
        .title(title)
        .child(
            Grid::new(bind(format!("/context/metadata/extend_json/{field}")))
                .max_cross_axis_extent(120.0)
                .main_axis_extent(36.0)
                .cross_axis_spacing(8.0)
                .main_axis_spacing(8.0)
                .padding(0.0)
                .empty_text(bind("/context/labels/unnamed"))
                .template(Badge::new(bind("/item"))),
        )
        .into()
}

fn episodes() -> UiNode {
    Column::new()
        .padding(bind("/context/layout/content_padding"))
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .child(
            List::new(bind("/context/metadata/children"))
                .filter(
                    "extend/cosmox:origin_key",
                    literal(json!({ "prefix": "anime:season:" })),
                )
                .padding(0.0)
                .spacing(12.0)
                .empty_text(bind("/context/labels/unnamed"))
                .template(
                    Section::new().title(bind("/item/name")).child(
                        List::new(bind("/item/children"))
                            .filter("type", "file")
                            .sort(literal(json!([
                                {
                                    "path": "extend_json/anime-episode:episode_number",
                                    "order": "asc",
                                    "type": "number"
                                }
                            ])))
                            .padding(0.0)
                            .spacing(8.0)
                            .empty_text(bind("/context/labels/unnamed"))
                            .template(
                                ListTile::new(bind("/item/name"))
                                    .subtitle(bind("/item/extend/anime-episode:duration_minutes"))
                                    .on_tap(invoke_command(
                                        "play_media",
                                        [("node_id", bind("/item/id"))],
                                    )),
                            ),
                    ),
                ),
        )
        .into()
}

fn cast() -> UiNode {
    Column::new()
        .padding(bind("/context/layout/content_padding"))
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .child(
            List::new(bind("/context/metadata/children"))
                .filter("name", "Cast")
                .padding(0.0)
                .spacing(12.0)
                .empty_text(bind("/context/labels/unnamed"))
                .template(
                    Section::new().title(bind("/item/name")).child(
                        List::new(bind("/item/children"))
                            .padding(0.0)
                            .spacing(12.0)
                            .empty_text(bind("/context/labels/unnamed"))
                            .template(
                                Section::new()
                                    .title(bind("/item/name"))
                                    .subtitle(bind("/item/extend_json/anime-character:role"))
                                    .on_tap(invoke_command(
                                        "open_metadata",
                                        [("node_id", bind("/item/id"))],
                                    ))
                                    .child(
                                        Image::new(bind("/item/cover_file_map_id"))
                                            .width(100.0)
                                            .height(133.0)
                                            .fit(ImageFit::Cover),
                                    )
                                    .child(
                                        List::new(bind(
                                            "/item/extend_json/anime-character:voice_actors",
                                        ))
                                        .padding(0.0)
                                        .spacing(4.0)
                                        .template(
                                            Text::new(bind("/item/name")).style(TextStyle::Caption),
                                        ),
                                    ),
                            ),
                    ),
                ),
        )
        .into()
}
