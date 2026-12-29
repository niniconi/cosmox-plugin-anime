use cosmox_sdui::prelude::*;

pub fn document() -> UiDocument {
    UiDocument::v1(
        Section::new()
            .title("Anime")
            .subtitle(bind("/context/library/description"))
            .child(Row::new().spacing(8.0).child(Badge::new("Library"))),
    )
}
