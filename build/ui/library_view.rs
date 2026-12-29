use cosmox_sdui::prelude::*;

const LETTERS: [&str; 27] = [
    "#", "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R",
    "S", "T", "U", "V", "W", "X", "Y", "Z",
];

pub fn document() -> UiDocument {
    UiDocument::v1(
        Stack::new()
            .child(
                Column::new()
                    .cross_axis_alignment(CrossAxisAlignment::Stretch)
                    .spacing(12.0)
                    .padding(EdgeInsets::ltrb(0.0, 0.0, 40.0, 0.0))
                    .child(
                        Grid::new(bind("/context/all_resources"))
                            .filter("level", 1)
                            .max_cross_axis_extent(180.0)
                            .main_axis_extent(290.0)
                            .cross_axis_spacing(12.0)
                            .main_axis_spacing(16.0)
                            .padding(0.0)
                            .empty_text(bind("/context/labels.empty"))
                            .template(
                                Card::new(bind("/item/name"))
                                    .subtitle(bind("/item/description"))
                                    .cover(bind("/item/cover"))
                                    .cover_height(190.0)
                                    .on_tap(open_resource(bind("/item/rid"))),
                            ),
                    ),
            )
            .child(AlphabetIndex::new(LETTERS).direction(Direction::Vertical)),
    )
}
