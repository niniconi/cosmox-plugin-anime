use cosmox_sdui::prelude::*;
use serde_json::json;

pub fn document() -> UiDocument {
    UiDocument::v1(
        Tabs::from_labels(["Overview", "Episodes", "Cast"])
            .placement("header")
            .child(overview())
            .child(episodes())
            .child(cast()),
    )
}

fn overview() -> UiNode {
    Container::new()
        .child(
            Section::new().title("Plot Summary").child(
                Text::new(bind("/context/metadata/description"))
                    .role(Typography::Body)
                    .style(
                        UiStyle::new()
                            .font_size(15.0)
                            .line_height(1.6)
                            .color("on_surface_variant"),
                    ),
            ),
        )
        .child(
            Section::new()
                .title("Core Tags")
                .child(tag_collection("anime:genres"))
                .child(tag_collection("anime:studios")),
        )
        .child(
            Section::new().title("Staff").child(
                Collection::new(bind("/context/metadata/children"))
                    .filter("name", "Staff")
                    .layout(CollectionLayout::List)
                    .empty_text(bind("/context/labels/unnamed"))
                    .template(
                        Collection::new(bind("/item/children"))
                            .layout(CollectionLayout::Grid)
                            .variant(CollectionVariant::Avatar)
                            .empty_text(bind("/context/labels/unnamed"))
                            .template(
                                Item::new(bind("/item/name"))
                                    .subtitle(bind("/item/extend_json/anime-staff:career"))
                                    .media(bind("/item/cover_file_map_id")),
                            ),
                    ),
            ),
        )
        .child(
            Collection::new(bind("/context/metadata/property_groups"))
                .layout(CollectionLayout::List)
                .empty_text(bind("/context/labels/unnamed"))
                .template(
                    Section::new()
                        .title(bind("/item/label"))
                        .child(DefinitionList::new(bind("/item/items"))),
                ),
        )
        .style(UiStyle::new().padding(bind("/context/layout/content_padding")))
        .into()
}

fn tag_collection(field: &str) -> UiNode {
    Collection::new(bind(format!("/context/metadata/extend_json/{field}")))
        .layout(CollectionLayout::Wrap)
        .empty_text(bind("/context/labels/unnamed"))
        .template(
            Badge::new(bind("/item")).style(
                UiStyle::new()
                    .background("surface_container_highest")
                    .color("on_surface")
                    .radius(8.0),
            ),
        )
        .into()
}

fn episodes() -> UiNode {
    Container::new()
        .child(
            Collection::new(bind("/context/metadata/children"))
                .filter(
                    "extend/cosmox:origin_key",
                    literal(json!({ "prefix": "anime:season:" })),
                )
                .layout(CollectionLayout::List)
                .empty_text("Episode List")
                .template(
                    Section::new()
                        .title(bind("/item/name"))
                        .subtitle(bind("/item/description"))
                        .icon("video")
                        .collapsible(true)
                        .child(
                            Collection::new(bind("/item/children"))
                                .filter("type", "file")
                                .sort(literal(json!([
                                    {
                                        "path": "extend_json/anime-episode:episode_number",
                                        "order": "asc",
                                        "type": "number"
                                    }
                                ])))
                                .layout(CollectionLayout::List)
                                .empty_text(bind("/context/labels/unnamed"))
                                .template(
                                    Item::new(bind("/item/name"))
                                        .subtitle(bind(
                                            "/item/extend/anime-episode:duration_minutes",
                                        ))
                                        .icon("play_circle")
                                        .variant(CollectionVariant::Row)
                                        .on_tap(invoke_command(
                                            "play_media",
                                            [("node_id", bind("/item/id"))],
                                        )),
                                ),
                        ),
                ),
        )
        .style(UiStyle::new().padding(bind("/context/layout/content_padding")))
        .into()
}

fn cast() -> UiNode {
    Container::new()
        .child(
            Collection::new(bind("/context/metadata/children"))
                .filter("name", "Cast")
                .layout(CollectionLayout::List)
                .empty_text(bind("/context/labels/unnamed"))
                .template(
                    Collection::new(bind("/item/children"))
                        .layout(CollectionLayout::Grid)
                        .variant(CollectionVariant::Card)
                        .empty_text(bind("/context/labels/unnamed"))
                        .template(
                            Item::new(bind("/item/name"))
                                .subtitle(bind("/item/extend_json/anime-character:role"))
                                .media(bind("/item/cover_file_map_id"))
                                .on_tap(invoke_command(
                                    "open_metadata",
                                    [("node_id", bind("/item/id"))],
                                ))
                                .child(
                                    Collection::new(bind(
                                        "/item/extend_json/anime-character:voice_actors",
                                    ))
                                    .layout(CollectionLayout::Wrap)
                                    .empty_text("")
                                    .template(
                                        Text::new(bind("/item/name"))
                                            .role(Typography::Caption)
                                            .style(UiStyle::new().font_size(11.0)),
                                    ),
                                )
                                .style(
                                    UiStyle::new()
                                        .background("surface_container_low")
                                        .radius(12.0)
                                        .border(literal(json!({
                                            "color": "outline_variant",
                                            "width": 1
                                        }))),
                                ),
                        ),
                ),
        )
        .style(UiStyle::new().padding(bind("/context/layout/content_padding")))
        .into()
}
