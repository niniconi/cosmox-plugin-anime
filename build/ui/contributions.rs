use cosmox_sdui::prelude::UiContributionManifest;

pub fn manifest() -> Vec<UiContributionManifest> {
    vec![
        UiContributionManifest {
            id: "anime_library_header".to_owned(),
            slot: "library.view.header".to_owned(),
            document: "ui/header.json".to_owned(),
            priority: 10,
        },
        UiContributionManifest {
            id: "anime_library_content".to_owned(),
            slot: "library.view.content".to_owned(),
            document: "ui/library_view.json".to_owned(),
            priority: 10,
        },
        UiContributionManifest {
            id: "anime_library_footer".to_owned(),
            slot: "library.view.footer".to_owned(),
            document: "ui/footer.json".to_owned(),
            priority: 10,
        },
    ]
}
