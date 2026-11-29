use a2ui::{CheckRule, DataBinding, DynamicBoolean, Event};
use sdui::{Element, EventExt};
use serde_json::json;

use crate::basic::v1::{
    self, AudioPlayer, Button, ButtonVariant, Card, CheckBox, ChoicePicker,
    ChoicePickerDisplayStyle, ChoicePickerVariant, Column, DateTimeInput, Divider, Icon, Image,
    ImageFit, ImageVariant, List, ListDirection, Modal, Row, Slider, Tabs, TabsTab, Text, TextField,
    TextFieldVariant, TextVariant, Video,
};
use crate::state::{Gallery, TodoApp};

#[allow(clippy::too_many_lines, reason = "the fixture lists the complete Basic contract")]
#[must_use]
pub fn view(_gallery: &Gallery) -> Element {
    let paths = TodoApp::paths().gallery();
    let children = vec![
        Text::new("Basic Catalog Gallery").into(),
        Text::new("Every control uses standard A2UI messages")
            .variant(TextVariant::Caption)
            .into(),
        Row::new((
            Button::new(
                Text::new("Return to Todo"),
                Event::new("show_todo").on(|state: &TodoApp, _| state.show_todo()),
            ),
            Button::new(
                Text::new("A2UI documentation"),
                v1::functions::open_url("https://a2ui.org/"),
            )
            .variant(ButtonVariant::Borderless),
        ))
        .into(),
        Card::new(Column::new((
            Row::new((
                Image::new(paths.image_url())
                    .description("A2UI gallery placeholder")
                    .fit(ImageFit::Contain)
                    .variant(ImageVariant::SmallFeature),
                Icon::new("check"),
            )),
            Video::new("https://example.com/movie.mp4").poster_url("/gallery.svg"),
            AudioPlayer::new("https://example.com/audio.mp3")
                .description("Gallery audio controls"),
        )))
        .into(),
        Divider::new().into(),
        List::new((
            Text::new("Static list item one"),
            Text::new("Static list item two"),
        ))
        .direction(ListDirection::Horizontal)
        .into(),
        Tabs::new([
            TabsTab::new("Gallery", Text::new("Basic Catalog Gallery")),
            TabsTab::new(
                "Messages",
                Text::new("Every control uses standard A2UI messages").variant(TextVariant::Caption),
            ),
        ])
        .into(),
        Element::from(Modal::new(
            Button::new(
                Text::new("Open gallery notes"),
                Event::new("gallery_modal")
                    .on(|state: &TodoApp, _| state.gallery_modal_opened()),
            ),
            Column::new((
                Text::new("Modal content remains in the same A2UI surface."),
                Text::new(v1::functions::format_string(
                    "Modal openings: ${/gallery/modalOpenings}",
                )),
            )),
        ))
        .property(
            "@accessibility",
            json!({"label": "Gallery notes", "description": "Basic Modal fixture"}),
        ),
        TextField::new("Gallery email", paths.text())
            .placeholder("name@example.com")
            .variant(TextFieldVariant::ShortText)
            .checks([
                CheckRule::new(v1::functions::required(paths.text())).message("Enter an email"),
                CheckRule::new(v1::functions::length(paths.text()).min(3).max(120))
                    .message("Use 3 to 120 characters"),
                CheckRule::new(v1::functions::regex("^\\S+@\\S+\\.\\S+$", paths.text()))
                    .message("Use one contiguous email address"),
                CheckRule::new(v1::functions::email(paths.text())).message("Enter a valid email"),
            ])
            .into(),
        CheckBox::new("Enable gallery reset", paths.accepted()).into(),
        ChoicePicker::new(
            json!([
                {"label": "Svelte", "value": "svelte"},
                {"label": "Lit", "value": "lit"},
                {"label": "Rust", "value": "rust"},
            ]),
            DataBinding::from(paths.choices()),
        )
        .label("Renderer choices")
        .variant(ChoicePickerVariant::MultipleSelection)
        .display_style(ChoicePickerDisplayStyle::Chips)
        .filterable(true)
        .into(),
        Slider::new(paths.amount(), 100.0)
            .label("Gallery amount")
            .min(0.0)
            .steps(10)
            .checks([CheckRule::new(v1::functions::numeric(paths.amount()).min(0.0).max(100.0))
                .message("Use an amount from 0 to 100")])
            .into(),
        DateTimeInput::new(paths.timestamp())
            .label("Gallery timestamp")
            .enable_date(true)
            .enable_time(true)
            .min("2026-01-01T00:00:00Z")
            .max("2026-12-31T23:59:59Z")
            .into(),
        Card::new(Column::new((
            Text::new(v1::functions::format_string(
                "Contact: ${/gallery/text}. Modal openings: ${/gallery/modalOpenings}",
            )),
            Text::new(v1::functions::format_number(paths.amount()).decimals(0)),
            Text::new(v1::functions::format_currency("USD", paths.amount()).decimals(0)),
            Text::new(v1::functions::format_date(
                "yyyy-MM-dd HH:mm",
                paths.timestamp(),
            )),
            Text::new(
                v1::functions::pluralize("gallery items", paths.count()).one("gallery item"),
            ),
            Button::new(
                Text::new("Reset gallery"),
                Event::new("reset_gallery").on(|state: &TodoApp, _| state.reset_gallery()),
            )
            .checks([CheckRule::new(v1::functions::and(json!([
                DynamicBoolean::from(v1::functions::required(paths.text())),
                DynamicBoolean::from(v1::functions::or(json!([
                    DynamicBoolean::from(paths.accepted()),
                    DynamicBoolean::from(v1::functions::not(v1::functions::required(
                        paths.text(),
                    ))),
                ]))),
            ])))
            .message("Enter an email and enable gallery reset")]),
        )))
        .into(),
    ];

    Column::new(children).into()
}
