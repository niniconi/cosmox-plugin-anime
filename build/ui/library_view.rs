use cosmox_sdui::prelude::*;

const LETTERS: [&str; 27] = [
    "#", "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R",
    "S", "T", "U", "V", "W", "X", "Y", "Z",
];

pub fn document() -> UiDocument {
    UiDocument::v1(
        Stack::new()
            .child(
                Container::new()
                    .child(
                        Collection::new(bind("/context/all_resources"))
                            .filter("level", 1)
                            .layout(CollectionLayout::Grid)
                            .variant(CollectionVariant::Card)
                            .empty_text(bind("/context/labels.empty"))
                            .template(
                                Item::new(bind("/item/name"))
                                    .subtitle(bind("/item/description"))
                                    .media(bind("/item/cover"))
                                    .on_tap(open_resource(bind("/item/rid"))),
                            ),
                    )
                    .style(
                        UiStyle::new()
                            .padding(Insets::ltrb(0.0, 0.0, 40.0, 0.0))
                            .gap(12.0),
                    ),
            )
            .child(AlphabetIndex::new(LETTERS).direction(Direction::Vertical)),
    )
}
