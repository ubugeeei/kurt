use gtk::traits::BoxExt;

use crate::{
    http::fetch::{fetch_html_response, fetch_text_resource, resolve_url},
    javascript::glasper::js::JavaScriptRuntime,
    render::{
        dom::{
            document::Document,
            element::Element,
            node::{Node, NodeType},
        },
        layout::create_layout_document,
        parser::css::stylesheet::parse_css,
        parser::html_legacy::parser::parse_html,
        styled_node::create_styled_document,
    },
};
pub fn render_by_url(url: &str, scrolled_window: &gtk::ScrolledWindow, _refresh_btn: &gtk::Button) {
    // reset document_container
    let document_container = gtk::Box::new(gtk::Orientation::Vertical, 6);
    scrolled_window.set_child(Some(&document_container));

    if url.is_empty() {
        let default_title = gtk::Label::builder()
            .label("Hello, kurt browser!")
            .css_classes(vec!["default-title".to_string()])
            .build();
        let default_text = gtk::Label::builder()
            .label("Type \"localhost:3000\" and enter to get HTML!")
            .css_classes(vec!["default-text".to_string()])
            .build();
        document_container.append(&default_title);
        document_container.append(&default_text);
    } else {
        // refresh_btn.set_icon_name("window-close");
        let response = fetch_html_response(&url);
        let html = response.body;
        println!("---------------------------------------------------------");
        println!("[\x1b[32mFetch HTML: (url: {})\x1b[0m]", response.url);
        println!("---------------------------------------------------------");
        println!("content");
        if html.len() > 100 {
            println!("\n\x1b[30m{}\n...\x1b[0m\n", &html[..100]);
        } else {
            println!("{}", html);
        }
        render_document(&html, &response.url, &document_container);
        // refresh_btn.set_icon_name("view-refresh"); // FIXME: not working!
    }
}

pub fn render_document(html: &str, base_url: &str, main_container: &gtk::Box) {
    let document = parse_html(&html).unwrap();
    println!("---------------------------------------------------------");
    println!("[\x1b[32mParse Document\x1b[0m]");
    println!("---------------------------------------------------------");
    println!("content");
    println!("\n\x1b[30m{}\n...\x1b[0m\n", debug_preview(&document));

    println!("---------------------------------------------------------");
    println!("[\x1b[32mJavaScript Execution\x1b[0m]");
    println!("---------------------------------------------------------");
    println!("log");
    let mut javascript_runtime = JavaScriptRuntime::new();
    let style_string = load(&mut javascript_runtime, &document, base_url);

    let default_stylesheets = std::fs::read_to_string("./assets/css/default.css").unwrap();
    let style_string = format!("{}\n{}", default_stylesheets, style_string);
    let cssom = parse_css(style_string).unwrap();
    println!("---------------------------------------------------------");
    println!("[\x1b[32mParse CSSOM: (default css)\x1b[0m]");
    println!("---------------------------------------------------------");
    println!("content");
    println!("\n\x1b[30m{}\n...\x1b[0m\n", debug_preview(&cssom));

    let styled_document = create_styled_document(&document, &cssom);
    let layout_document = create_layout_document(styled_document);
    println!("---------------------------------------------------------");
    println!("[\x1b[32mGenerate Layout Document\x1b[0m]");
    println!("---------------------------------------------------------");
    println!("content");
    println!(
        "\n\x1b[30m{}\n...\x1b[0m\n",
        debug_preview(&layout_document.top_box)
    );

    println!("---------------------------------------------------------");
    println!("[\x1b[32mPaint Content\x1b[0m]");
    println!("---------------------------------------------------------");
    crate::render::paint::paint_document(&layout_document.top_box, &main_container, base_url);
    println!("done.");
}

type CSSString = String;
/// load script and styles
pub fn load(js_runtime: &mut JavaScriptRuntime, dom: &Document, base_url: &str) -> CSSString {
    let mut css = String::new();
    let mut current_base_url = base_url.to_string();

    let root_element = &dom.document_element;
    fn _load(
        js_runtime: &mut JavaScriptRuntime,
        node: &Node,
        css: &mut CSSString,
        base_url: &mut String,
    ) -> CSSString {
        match node.node_type {
            NodeType::Element(ref element) => {
                if element.tag_name == "base" {
                    if let Some(href) = element
                        .attributes
                        .get("href")
                        .and_then(|href| resolve_url(base_url.as_str(), href))
                    {
                        *base_url = href;
                    }
                } else if element.tag_name == "script" {
                    if let Some(src) = element
                        .attributes
                        .get("src")
                        .and_then(|src| resolve_url(base_url.as_str(), src))
                    {
                        if let Ok(response) = fetch_text_resource(&src) {
                            let _ = js_runtime.execute(response.body);
                        }
                        return css.to_string();
                    }
                    for child in node.children.iter() {
                        match child.node_type {
                            NodeType::Text(ref text) => {
                                let script = text.data.clone();
                                let _ = js_runtime.execute(script);
                            }
                            _ => (),
                        }
                    }
                } else if element.tag_name == "link" && is_stylesheet_link(element) {
                    if let Some(href) = element
                        .attributes
                        .get("href")
                        .and_then(|href| resolve_url(base_url.as_str(), href))
                    {
                        if let Ok(response) = fetch_text_resource(&href) {
                            css.push('\n');
                            css.push_str(&response.body);
                        }
                    }
                } else if element.tag_name == "style" {
                    for child in node.children.iter() {
                        match child.node_type {
                            NodeType::Text(ref text) => {
                                css.push_str(&text.data);
                            }
                            _ => (),
                        }
                    }
                } else {
                    for child in node.children.iter() {
                        _load(js_runtime, child, css, base_url);
                    }
                }
            }
            _ => (),
        };
        css.to_string()
    }

    _load(js_runtime, root_element, &mut css, &mut current_base_url);

    return css;
}

fn is_stylesheet_link(element: &Element) -> bool {
    element
        .attributes
        .get("rel")
        .map(|rel| {
            rel.split_ascii_whitespace()
                .any(|token| token.eq_ignore_ascii_case("stylesheet"))
        })
        .unwrap_or(false)
}

fn debug_preview<T: std::fmt::Debug>(value: &T) -> String {
    let raw = format!("{:?}", value);
    raw.chars().take(100).collect()
}
