use std::{
    collections::hash_map::DefaultHasher,
    fs,
    hash::{Hash, Hasher},
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

use crate::{
    http::fetch::{fetch_bytes_resource, resolve_url},
    render::{
        cssom::{CSSValue, Unit},
        dom::{element::Element, node::NodeType},
        layout::{BoxType, LayoutBox},
        styled_node::PropertyMap,
    },
};
use gtk::{glib::Cast, prelude::*};

const DEFAULT_FONT_SIZE: f32 = 16.0;
const DEFAULT_VIEWPORT_WIDTH: f32 = 1200.0;
const DEFAULT_VIEWPORT_HEIGHT: f32 = 800.0;

static STYLE_COUNTER: AtomicUsize = AtomicUsize::new(0);

pub fn paint_document(layout: &LayoutBox, main_container: &gtk::Box, base_url: &str) {
    if let Some(widget) = build_widget(layout, base_url) {
        main_container.append(&widget);
    }
}

fn build_widget(layout: &LayoutBox, base_url: &str) -> Option<gtk::Widget> {
    match layout.box_type {
        BoxType::NoneBox => None,
        BoxType::AnonymousBox => {
            build_container(layout, gtk::Orientation::Horizontal, None, base_url)
        }
        BoxType::BlockBox | BoxType::InlineBox => {
            let props = layout.box_props.as_ref()?;
            match props.node_type {
                NodeType::Text(text_node) => build_text_widget(&text_node.data, &props.properties),
                NodeType::Element(element) => {
                    build_element_widget(layout, element, &props.properties, base_url)
                }
            }
        }
    }
}

fn build_element_widget(
    layout: &LayoutBox,
    element: &Element,
    properties: &PropertyMap,
    base_url: &str,
) -> Option<gtk::Widget> {
    match element.tag_name.as_str() {
        "script" | "style" | "head" | "meta" | "title" | "link" | "base" => None,
        "hr" => {
            let separator = gtk::Separator::new(gtk::Orientation::Horizontal);
            apply_widget_style(&separator, properties);
            Some(separator.upcast())
        }
        "br" => build_line_break(properties),
        "img" => build_image_widget(element, properties, base_url),
        "table" => build_table_container(layout, properties, base_url),
        "thead" | "tbody" | "tfoot" => build_container(
            layout,
            gtk::Orientation::Vertical,
            Some(properties),
            base_url,
        ),
        "tr" => build_table_row(layout, properties, base_url),
        "th" | "td" => build_table_cell(layout, properties, base_url),
        "ul" => build_list_container(layout, properties, base_url, ListKind::Unordered),
        "ol" => build_list_container(layout, properties, base_url, ListKind::Ordered),
        "li" => build_list_item(layout, properties, base_url, None),
        "a" => build_link_widget(layout, element, properties, base_url),
        "button" => build_button_widget(layout, properties),
        "input" => build_input_widget(element, properties, base_url),
        "textarea" => build_textarea_widget(layout, properties),
        "select" => build_select_widget(layout, properties),
        "option" => None,
        _ => {
            let orientation = match layout.box_type {
                BoxType::BlockBox => gtk::Orientation::Vertical,
                _ => gtk::Orientation::Horizontal,
            };
            build_container(layout, orientation, Some(properties), base_url)
        }
    }
}

fn build_line_break(properties: &PropertyMap) -> Option<gtk::Widget> {
    let label = gtk::Label::new(Some("\n"));
    label.set_xalign(0.0);
    apply_widget_style(&label, properties);
    Some(label.upcast())
}

fn build_list_container(
    layout: &LayoutBox,
    properties: &PropertyMap,
    base_url: &str,
    kind: ListKind,
) -> Option<gtk::Widget> {
    let container = gtk::Box::new(gtk::Orientation::Vertical, 6);
    container.set_hexpand(true);
    apply_widget_style(&container, properties);

    let mut item_index = 0usize;
    for child in layout.children.iter() {
        if is_list_item_layout(child) {
            item_index += 1;
            let marker = match kind {
                ListKind::Ordered => format!("{}.", item_index),
                ListKind::Unordered => "•".to_string(),
            };

            if let Some(widget) = child
                .box_props
                .as_ref()
                .map(|props| build_list_item(child, &props.properties, base_url, Some(marker)))
                .flatten()
            {
                container.append(&widget);
            }
        } else if let Some(widget) = build_widget(child, base_url) {
            container.append(&widget);
        }
    }

    Some(container.upcast())
}

fn build_table_container(
    layout: &LayoutBox,
    properties: &PropertyMap,
    base_url: &str,
) -> Option<gtk::Widget> {
    let container = gtk::Box::new(gtk::Orientation::Vertical, 0);
    container.set_hexpand(true);
    apply_widget_style(&container, properties);

    for child in layout.children.iter() {
        if let Some(widget) = build_widget(child, base_url) {
            container.append(&widget);
        }
    }

    Some(container.upcast())
}

fn build_table_row(
    layout: &LayoutBox,
    properties: &PropertyMap,
    base_url: &str,
) -> Option<gtk::Widget> {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    row.set_hexpand(true);
    row.set_valign(gtk::Align::Start);
    apply_widget_style(&row, properties);

    for child in layout.children.iter() {
        if let Some(widget) = build_widget(child, base_url) {
            widget.set_hexpand(true);
            row.append(&widget);
        }
    }

    Some(row.upcast())
}

fn build_table_cell(
    layout: &LayoutBox,
    properties: &PropertyMap,
    base_url: &str,
) -> Option<gtk::Widget> {
    let cell = gtk::Box::new(gtk::Orientation::Vertical, 4);
    cell.set_hexpand(true);
    cell.set_valign(gtk::Align::Start);
    apply_widget_style(&cell, properties);

    for child in layout.children.iter() {
        if let Some(widget) = build_widget(child, base_url) {
            cell.append(&widget);
        }
    }

    Some(cell.upcast())
}

fn build_list_item(
    layout: &LayoutBox,
    properties: &PropertyMap,
    base_url: &str,
    marker: Option<String>,
) -> Option<gtk::Widget> {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    row.set_hexpand(true);

    let marker = gtk::Label::new(Some(marker.as_deref().unwrap_or("•")));
    marker.set_xalign(0.0);
    marker.set_valign(gtk::Align::Start);
    apply_widget_style(&marker, properties);
    row.append(&marker);

    let content = gtk::Box::new(gtk::Orientation::Vertical, 4);
    content.set_hexpand(true);
    for child in layout.children.iter() {
        if let Some(widget) = build_widget(child, base_url) {
            content.append(&widget);
        }
    }

    apply_widget_style(&row, properties);
    row.append(&content);
    Some(row.upcast())
}

fn build_image_widget(
    element: &Element,
    properties: &PropertyMap,
    base_url: &str,
) -> Option<gtk::Widget> {
    let description = element
        .attributes
        .get("alt")
        .cloned()
        .or_else(|| element.attributes.get("src").cloned())
        .unwrap_or_else(|| "[image]".to_string());

    if let Some(src) = element
        .attributes
        .get("src")
        .and_then(|src| resolve_url(base_url, src))
    {
        if let Ok((resolved_src, bytes)) = fetch_bytes_resource(&src) {
            if let Some(path) = cache_image_bytes(&resolved_src, &bytes) {
                let picture = gtk::Picture::for_filename(&path);
                picture.set_alternative_text(Some(&description));
                picture.set_can_shrink(true);
                picture.set_keep_aspect_ratio(true);
                apply_widget_style(&picture, properties);
                return Some(picture.upcast());
            }
        }
    }

    let label = gtk::Label::new(Some(&description));
    label.set_xalign(0.0);
    label.set_wrap(true);
    apply_widget_style(&label, properties);
    Some(label.upcast())
}

fn build_link_widget(
    layout: &LayoutBox,
    element: &Element,
    properties: &PropertyMap,
    base_url: &str,
) -> Option<gtk::Widget> {
    let href = match element
        .attributes
        .get("href")
        .and_then(|href| resolve_url(base_url, href).or_else(|| Some(href.to_string())))
    {
        Some(href) => href,
        None => {
            return build_container(
                layout,
                gtk::Orientation::Horizontal,
                Some(properties),
                base_url,
            )
        }
    };

    let label_text = extract_text_content(layout).unwrap_or_else(|| href.clone());
    let link = gtk::LinkButton::with_label(&href, &label_text);
    link.set_halign(gtk::Align::Start);
    link.set_has_frame(false);
    apply_widget_style(&link, properties);
    Some(link.upcast())
}

fn build_button_widget(layout: &LayoutBox, properties: &PropertyMap) -> Option<gtk::Widget> {
    let label = extract_text_content(layout).unwrap_or_else(|| "Button".to_string());
    let button = gtk::Button::with_label(&label);
    button.set_sensitive(false);
    button.set_halign(gtk::Align::Start);
    apply_widget_style(&button, properties);
    Some(button.upcast())
}

fn build_input_widget(
    element: &Element,
    properties: &PropertyMap,
    base_url: &str,
) -> Option<gtk::Widget> {
    let input_type = element
        .attributes
        .get("type")
        .map(|value| value.to_ascii_lowercase())
        .unwrap_or_else(|| "text".to_string());

    match input_type.as_str() {
        "hidden" => None,
        "submit" | "button" | "reset" => {
            let label = element
                .attributes
                .get("value")
                .cloned()
                .unwrap_or_else(|| default_button_label(input_type.as_str()).to_string());
            let button = gtk::Button::with_label(&label);
            button.set_sensitive(false);
            button.set_halign(gtk::Align::Start);
            apply_widget_style(&button, properties);
            Some(button.upcast())
        }
        "checkbox" | "radio" => {
            let label = element.attributes.get("value").cloned().unwrap_or_default();
            let check = if label.is_empty() {
                gtk::CheckButton::new()
            } else {
                gtk::CheckButton::with_label(&label)
            };
            check.set_active(element.attributes.contains_key("checked"));
            check.set_sensitive(false);
            check.set_halign(gtk::Align::Start);
            apply_widget_style(&check, properties);
            Some(check.upcast())
        }
        "image" => build_image_widget(element, properties, base_url),
        _ => {
            let entry = gtk::Entry::new();
            entry.set_editable(false);
            entry.set_sensitive(false);
            entry.set_halign(gtk::Align::Start);
            if let Some(value) = element.attributes.get("value") {
                entry.set_text(value);
            }
            if let Some(placeholder) = element.attributes.get("placeholder") {
                entry.set_placeholder_text(Some(placeholder));
            }
            if input_type == "password" {
                entry.set_visibility(false);
            }
            apply_widget_style(&entry, properties);
            Some(entry.upcast())
        }
    }
}

fn build_textarea_widget(layout: &LayoutBox, properties: &PropertyMap) -> Option<gtk::Widget> {
    let text = extract_raw_text_content(layout);
    let view = gtk::TextView::new();
    view.buffer().set_text(text.trim());
    view.set_editable(false);
    view.set_cursor_visible(false);
    view.set_wrap_mode(gtk::WrapMode::WordChar);
    view.set_halign(gtk::Align::Fill);
    apply_widget_style(&view, properties);
    Some(view.upcast())
}

fn build_select_widget(layout: &LayoutBox, properties: &PropertyMap) -> Option<gtk::Widget> {
    let options = collect_option_items(layout);
    if options.is_empty() {
        return None;
    }

    let combo = gtk::ComboBoxText::new();
    combo.set_sensitive(false);
    combo.set_halign(gtk::Align::Start);
    combo.set_hexpand(true);

    let mut selected_id = None;
    for (index, option) in options.iter().enumerate() {
        let id = index.to_string();
        combo.append(Some(&id), &option.label);
        if option.selected {
            selected_id = Some(id);
        }
    }

    let active_id = selected_id.or_else(|| Some("0".to_string()));
    let _ = combo.set_active_id(active_id.as_deref());
    apply_widget_style(&combo, properties);
    Some(combo.upcast())
}

fn build_container(
    layout: &LayoutBox,
    orientation: gtk::Orientation,
    properties: Option<&PropertyMap>,
    base_url: &str,
) -> Option<gtk::Widget> {
    let container = gtk::Box::new(orientation, default_spacing(orientation));
    container.set_hexpand(true);
    container.set_valign(gtk::Align::Start);

    if let Some(properties) = properties {
        apply_widget_style(&container, properties);
    }

    for child in layout.children.iter() {
        if let Some(widget) = build_widget(child, base_url) {
            container.append(&widget);
        }
    }

    Some(container.upcast())
}

fn build_text_widget(text: &str, properties: &PropertyMap) -> Option<gtk::Widget> {
    let text = if is_preformatted(properties) {
        if text.is_empty() {
            return None;
        }
        text.to_string()
    } else {
        match normalize_text(text) {
            Some(text) => text,
            None => return None,
        }
    };

    let label = gtk::Label::new(Some(&text));
    label.set_xalign(text_alignment(properties));
    label.set_wrap(!is_preformatted(properties));
    label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    label.set_selectable(false);
    label.set_halign(gtk::Align::Start);
    apply_widget_style(&label, properties);
    Some(label.upcast())
}

fn apply_widget_style(widget: &impl IsA<gtk::Widget>, properties: &PropertyMap) {
    let widget = widget.as_ref();
    let font_size = resolved_font_size(properties).unwrap_or(DEFAULT_FONT_SIZE);
    let margins = resolved_box_sides(properties, "margin", font_size, DEFAULT_VIEWPORT_WIDTH);
    widget.set_margin_top(margins.top);
    widget.set_margin_end(margins.right);
    widget.set_margin_bottom(margins.bottom);
    widget.set_margin_start(margins.left);

    if let Some(width) = resolved_size(properties, "width", font_size, DEFAULT_VIEWPORT_WIDTH) {
        widget.set_width_request(width);
    }
    if let Some(height) = resolved_size(properties, "height", font_size, DEFAULT_VIEWPORT_HEIGHT) {
        widget.set_height_request(height);
    }

    let css = widget_css(properties);
    if css.is_empty() {
        return;
    }

    let provider = gtk::CssProvider::new();
    let class_name = format!(
        "kurt-node-{}",
        STYLE_COUNTER.fetch_add(1, Ordering::Relaxed)
    );
    provider.load_from_data(format!(".{} {{ {} }}", class_name, css).as_bytes());
    widget.style_context().add_class(&class_name);
    widget
        .style_context()
        .add_provider(&provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
}

fn widget_css(properties: &PropertyMap) -> String {
    let mut declarations = Vec::new();

    if let Some(value) = properties
        .get("background-color")
        .or_else(|| properties.get("background"))
    {
        declarations.push(format!("background-color: {};", to_css_literal(value)));
    }
    if let Some(value) = properties.get("color") {
        declarations.push(format!("color: {};", to_css_literal(value)));
    }
    if let Some(value) = properties.get("font-family") {
        declarations.push(format!("font-family: {};", to_css_literal(value)));
    }
    if let Some(value) = properties.get("font-size") {
        declarations.push(format!("font-size: {};", to_css_literal(value)));
    }
    if let Some(value) = properties.get("font-style") {
        declarations.push(format!("font-style: {};", to_css_literal(value)));
    }
    if let Some(value) = properties.get("font-weight") {
        declarations.push(format!("font-weight: {};", to_css_literal(value)));
    }
    if let Some(value) = properties.get("text-decoration") {
        declarations.push(format!("text-decoration: {};", to_css_literal(value)));
    }
    if let Some(value) = properties.get("border-radius") {
        declarations.push(format!("border-radius: {};", to_css_literal(value)));
    }
    if let Some(value) = properties.get("border-color") {
        declarations.push(format!("border-color: {};", to_css_literal(value)));
    }
    if let Some(value) = properties.get("border-style") {
        declarations.push(format!("border-style: {};", to_css_literal(value)));
    }
    if let Some(value) = properties.get("border-width") {
        declarations.push(format!("border-width: {};", to_css_literal(value)));
    }

    let padding = padding_css(properties);
    if !padding.is_empty() {
        declarations.push(padding);
    }

    declarations.join(" ")
}

fn padding_css(properties: &PropertyMap) -> String {
    let font_size = resolved_font_size(properties).unwrap_or(DEFAULT_FONT_SIZE);
    let padding = resolved_box_sides(properties, "padding", font_size, DEFAULT_VIEWPORT_WIDTH);

    if padding == BoxSides::default() {
        return String::new();
    }

    format!(
        "padding-top: {}px; padding-right: {}px; padding-bottom: {}px; padding-left: {}px;",
        padding.top, padding.right, padding.bottom, padding.left
    )
}

fn resolved_size(
    properties: &PropertyMap,
    name: &str,
    font_size: f32,
    viewport_base: f32,
) -> Option<i32> {
    properties
        .get(name)
        .and_then(|value| value_to_px(value, font_size, viewport_base))
        .map(|value| value.round() as i32)
}

fn resolved_font_size(properties: &PropertyMap) -> Option<f32> {
    properties
        .get("font-size")
        .and_then(|value| value_to_px(value, DEFAULT_FONT_SIZE, DEFAULT_FONT_SIZE))
}

fn resolved_box_sides(
    properties: &PropertyMap,
    prefix: &str,
    font_size: f32,
    viewport_base: f32,
) -> BoxSides {
    BoxSides {
        top: resolved_box_side(
            properties,
            &format!("{}-top", prefix),
            font_size,
            viewport_base,
        ),
        right: resolved_box_side(
            properties,
            &format!("{}-right", prefix),
            font_size,
            viewport_base,
        ),
        bottom: resolved_box_side(
            properties,
            &format!("{}-bottom", prefix),
            font_size,
            viewport_base,
        ),
        left: resolved_box_side(
            properties,
            &format!("{}-left", prefix),
            font_size,
            viewport_base,
        ),
    }
}

fn resolved_box_side(
    properties: &PropertyMap,
    name: &str,
    font_size: f32,
    viewport_base: f32,
) -> i32 {
    properties
        .get(name)
        .and_then(|value| value_to_px(value, font_size, viewport_base))
        .unwrap_or(0.0)
        .round() as i32
}

fn value_to_px(value: &CSSValue, font_size: f32, viewport_base: f32) -> Option<f32> {
    match value {
        CSSValue::Length((value, unit)) => Some(match unit {
            Unit::Px => *value,
            Unit::Rem => value * DEFAULT_FONT_SIZE,
            Unit::Em => value * font_size,
            Unit::Percent => viewport_base * value / 100.0,
        }),
        CSSValue::Number(value) => Some(*value),
        CSSValue::Keyword(keyword) if keyword == "auto" => None,
        _ => None,
    }
}

fn to_css_literal(value: &CSSValue) -> String {
    match value {
        CSSValue::Keyword(value) | CSSValue::Color(value) => value.clone(),
        CSSValue::Length((value, unit)) => format!("{}{}", trim_float(*value), unit_suffix(unit)),
        CSSValue::Number(value) => trim_float(*value),
        CSSValue::String(value) => format!("\"{}\"", value),
        CSSValue::List(values) => values
            .iter()
            .map(to_css_literal)
            .collect::<Vec<_>>()
            .join(" "),
    }
}

fn unit_suffix(unit: &Unit) -> &'static str {
    match unit {
        Unit::Px => "px",
        Unit::Rem => "rem",
        Unit::Em => "em",
        Unit::Percent => "%",
    }
}

fn trim_float(value: f32) -> String {
    if value.fract() == 0.0 {
        format!("{}", value as i32)
    } else {
        format!("{:.2}", value)
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    }
}

fn text_alignment(properties: &PropertyMap) -> f32 {
    match properties.get("text-align") {
        Some(CSSValue::Keyword(value)) if value == "center" => 0.5,
        Some(CSSValue::Keyword(value)) if value == "right" => 1.0,
        _ => 0.0,
    }
}

fn is_preformatted(properties: &PropertyMap) -> bool {
    matches!(
        properties.get("white-space"),
        Some(CSSValue::Keyword(value)) if value == "pre" || value == "pre-wrap"
    )
}

fn normalize_text(text: &str) -> Option<String> {
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        return None;
    }

    let mut normalized = String::new();
    if text
        .chars()
        .next()
        .map(|c| c.is_whitespace())
        .unwrap_or(false)
    {
        normalized.push(' ');
    }
    normalized.push_str(&collapsed);
    if text
        .chars()
        .last()
        .map(|c| c.is_whitespace())
        .unwrap_or(false)
    {
        normalized.push(' ');
    }
    Some(normalized)
}

fn extract_text_content(layout: &LayoutBox) -> Option<String> {
    let text = normalize_text(&extract_raw_text_content(layout))?;
    Some(text.trim().to_string())
}

fn collect_option_items(layout: &LayoutBox) -> Vec<SelectOption> {
    let mut options = Vec::new();
    collect_option_items_inner(layout, &mut options);
    options
}

fn collect_option_items_inner(layout: &LayoutBox, options: &mut Vec<SelectOption>) {
    if let Some(props) = layout.box_props.as_ref() {
        if let NodeType::Element(element) = props.node_type {
            if element.tag_name == "option" {
                let label = extract_text_content(layout).unwrap_or_default();
                options.push(SelectOption {
                    label,
                    selected: element.attributes.contains_key("selected"),
                });
                return;
            }
        }
    }

    for child in layout.children.iter() {
        collect_option_items_inner(child, options);
    }
}

fn extract_raw_text_content(layout: &LayoutBox) -> String {
    let mut content = String::new();
    extract_raw_text_content_inner(layout, &mut content);
    content
}

fn extract_raw_text_content_inner(layout: &LayoutBox, content: &mut String) {
    if let Some(props) = layout.box_props.as_ref() {
        if let NodeType::Text(text_node) = props.node_type {
            content.push_str(&text_node.data);
        }
    }

    for child in layout.children.iter() {
        extract_raw_text_content_inner(child, content);
    }
}

fn default_spacing(orientation: gtk::Orientation) -> i32 {
    match orientation {
        gtk::Orientation::Horizontal => 4,
        gtk::Orientation::Vertical => 8,
        _ => 0,
    }
}

fn is_list_item_layout(layout: &LayoutBox) -> bool {
    matches!(
        layout.box_props.as_ref().map(|props| props.node_type),
        Some(NodeType::Element(Element { tag_name, .. })) if tag_name == "li"
    )
}

fn default_button_label(input_type: &str) -> &'static str {
    match input_type {
        "submit" => "Submit",
        "reset" => "Reset",
        _ => "Button",
    }
}

fn cache_image_bytes(url: &str, bytes: &[u8]) -> Option<PathBuf> {
    let mut hasher = DefaultHasher::new();
    url.hash(&mut hasher);
    let filename = format!("{}.img", hasher.finish());
    let directory = std::env::temp_dir().join("kurt-image-cache");

    fs::create_dir_all(&directory).ok()?;
    let path = directory.join(filename);
    fs::write(&path, bytes).ok()?;
    Some(path)
}

#[derive(Debug, Default, PartialEq, Eq)]
struct BoxSides {
    top: i32,
    right: i32,
    bottom: i32,
    left: i32,
}

#[derive(Debug, Clone, Copy)]
enum ListKind {
    Ordered,
    Unordered,
}

#[derive(Debug, Clone)]
struct SelectOption {
    label: String,
    selected: bool,
}
