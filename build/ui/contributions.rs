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
        UiContributionManifest {
            id: "anime_resource_detail_header".to_owned(),
            slot: "resource.detail.header".to_owned(),
            document: "ui/resource_detail_header.json".to_owned(),
            priority: 10,
        },
        UiContributionManifest {
            id: "anime_resource_detail_content".to_owned(),
            slot: "resource.detail.content".to_owned(),
            document: "ui/resource_detail_content.json".to_owned(),
            priority: 10,
        },
    ]
}
