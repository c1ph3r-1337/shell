use gtk4 as gtk;
use gtk::prelude::*;
use libadwaita as adw;
use gtk4_layer_shell::{Layer, LayerShell, Edge};
use std::rc::Rc;
use std::cell::RefCell;
use uhs_core::*;

const CANVAS_WIDTH: i32 = 900;
const CANVAS_HEIGHT: i32 = 600;
const ASSETS_PATH: &str = "/home/harry/Projects/shell/uhs-rs/uhs-gui/src/images";

fn main() {
    let application = adw::Application::builder()
        .application_id("com.github.c1ph3r.uhs-gui")
        .build();

    application.connect_activate(build_ui);
    application.run();
}

fn get_asset(name: &str) -> String {
    format!("{}/{}", ASSETS_PATH, name)
}

fn get_preview_path(backend: &str) -> Option<String> {
    let path = format!("/home/harry/Projects/shell/uhs-rs/uhs-gui/src/Preview/{}.png", backend);
    if std::path::Path::new(&path).exists() {
        Some(path)
    } else {
        None
    }
}

fn build_ui(app: &adw::Application) {
    let paths = Rc::new(Paths::new());
    let themes = load_themes(&paths);
    let theme_names: Vec<String> = if themes.is_empty() {
        vec!["No themes found".to_string()]
    } else {
        let mut names: Vec<String> = themes.keys().cloned().collect();
        names.sort();
        names
    };
    let current_index = Rc::new(RefCell::new(0));

    let window = gtk::Window::builder()
        .application(app)
        .default_width(CANVAS_WIDTH)
        .default_height(CANVAS_HEIGHT)
        .title("Universal Hypr Shell")
        .css_classes(["main-window"])
        .build();

    // Init Layer Shell
    window.init_layer_shell();
    window.set_layer(Layer::Overlay);
    window.set_keyboard_mode(gtk4_layer_shell::KeyboardMode::OnDemand);
    window.set_anchor(Edge::Top, false);
    window.set_anchor(Edge::Bottom, false);
    window.set_anchor(Edge::Left, false);
    window.set_anchor(Edge::Right, false);

    let root_overlay = gtk::Overlay::new();
    let fixed_layout = gtk::Fixed::new();

    // 1. Background Frame
    let bg_frame = gtk::Picture::for_filename(get_asset("new-shell-transparent.svg"));
    bg_frame.set_size_request(CANVAS_WIDTH, CANVAS_HEIGHT);
    bg_frame.set_can_shrink(true);
    
    // 2. Interactive Buttons
    // Values are estimated based on 900x600 scale
    
    // MENU Button
    let menu_btn = create_svg_button("svgs/menu.svg", 120, 45);
    fixed_layout.put(&menu_btn, 175.0, 160.0);

    // PREV Button
    let prev_btn = create_svg_button("svgs/left.svg", 45, 45);
    fixed_layout.put(&prev_btn, 465.0, 160.0);

    // NEXT Button
    let next_btn = create_svg_button("svgs/right.svg", 45, 45);
    fixed_layout.put(&next_btn, 520.0, 160.0);

    // APPLY Button
    let apply_btn = create_svg_button("svgs/apply.svg", 120, 45);
    fixed_layout.put(&apply_btn, 620.0, 155.0);

    // CLOSE Button (at the top tab)
    let close_btn = create_svg_button("svgs/close-button.svg", 40, 60);
    fixed_layout.put(&close_btn, 735.0, 35.0);

    // 3. Central Preview
    let preview_box = gtk::Box::new(gtk::Orientation::Vertical, 10);
    preview_box.set_size_request(400, 300);
    preview_box.set_halign(gtk::Align::Center);
    
    let preview_image = gtk::Image::new();
    preview_image.set_pixel_size(320);
    preview_image.add_css_class("theme-preview");
    
    let theme_display = gtk::Label::new(None);
    theme_display.add_css_class("theme-title");

    preview_box.append(&preview_image);
    preview_box.append(&theme_display);
    
    fixed_layout.put(&preview_box, 250.0, 240.0);

    // --- Menu Popup Overlay ---
    let menu_overlay = gtk::Box::new(gtk::Orientation::Vertical, 20);
    menu_overlay.add_css_class("menu-overlay");
    menu_overlay.set_valign(gtk::Align::Center);
    menu_overlay.set_halign(gtk::Align::Center);
    menu_overlay.set_width_request(400);
    menu_overlay.set_height_request(320);
    menu_overlay.set_visible(false);

    let menu_header = gtk::Label::builder()
        .label("UHS Orchestrator")
        .css_classes(["menu-header"])
        .build();
    
    let author_label = gtk::Label::new(Some("Created by c1ph3r-1337"));
    author_label.add_css_class("credits-text");

    let revert_btn = gtk::Button::with_label("REVERT TO LAST THEME");
    revert_btn.add_css_class("revert-pill");

    let close_menu_msg = gtk::Button::with_label("CLOSE MENU");
    close_menu_msg.add_css_class("nav-btn-pill");

    menu_overlay.append(&menu_header);
    menu_overlay.append(&author_label);
    menu_overlay.append(&revert_btn);
    menu_overlay.append(&close_menu_msg);

    root_overlay.set_child(Some(&bg_frame));
    root_overlay.add_overlay(&fixed_layout);
    root_overlay.add_overlay(&menu_overlay);
    
    window.set_child(Some(&root_overlay));

    // UI Logic
    let update_ui = {
        let theme_names = theme_names.clone();
        let themes = themes.clone();
        let theme_display = theme_display.clone();
        let preview_image = preview_image.clone();
        let current_index = current_index.clone();
        
        move || {
            let idx = *current_index.borrow();
            let theme_name = &theme_names[idx];
            theme_display.set_label(theme_name);
            
            if let Some(theme) = themes.get(theme_name) {
                if let Some(path) = get_preview_path(&theme.backend) {
                    preview_image.set_from_file(Some(path));
                } else {
                    preview_image.set_icon_name(Some("image-missing-symbolic"));
                }
            }
        }
    };

    update_ui();

    // Handlers
    let update_ui_prev = update_ui.clone();
    let current_index_prev = current_index.clone();
    let names_len = theme_names.len();
    prev_btn.connect_clicked(move |_| {
        {
            let mut idx = current_index_prev.borrow_mut();
            if *idx == 0 { *idx = names_len - 1; } else { *idx -= 1; }
        }
        update_ui_prev();
    });

    let update_ui_next = update_ui.clone();
    let current_index_next = current_index.clone();
    next_btn.connect_clicked(move |_| {
        {
            let mut idx = current_index_next.borrow_mut();
            *idx = (*idx + 1) % names_len;
        }
        update_ui_next();
    });

    let current_index_apply = current_index.clone();
    let theme_names_apply = theme_names.clone();
    let paths_apply = paths.clone();
    apply_btn.connect_clicked(move |_| {
        let idx = *current_index_apply.borrow();
        let selected_theme = &theme_names_apply[idx];
        println!("Applying theme: {}", selected_theme);
        if let Err(e) = switch_to(&paths_apply, selected_theme, false, true, true) {
            eprintln!("Error applying theme: {}", e);
        }
    });

    close_btn.connect_clicked(move |w| {
        let win = w.root().and_downcast::<gtk::Window>().unwrap();
        win.close();
    });

    let menu_overlay_toggle = menu_overlay.clone();
    let toggle_menu = move || {
        let is_visible = menu_overlay_toggle.get_visible();
        menu_overlay_toggle.set_visible(!is_visible);
    };

    let toggle_menu_btn = toggle_menu.clone();
    menu_btn.connect_clicked(move |_| toggle_menu_btn());
    
    let toggle_menu_close = toggle_menu.clone();
    close_menu_msg.connect_clicked(move |_| toggle_menu_close());

    let paths_revert = paths.clone();
    revert_btn.connect_clicked(move |_| {
        let state = load_state(&paths_revert);
        if let Some(theme) = state.active_theme {
            if let Err(e) = switch_to(&paths_revert, &theme, false, true, true) {
                eprintln!("Error reverting: {}", e);
            }
        }
    });

    let toggle_menu_esc = toggle_menu.clone();
    let controller = gtk::EventControllerKey::new();
    controller.connect_key_pressed(move |_, key, _, _| {
        if key == gtk::gdk::Key::Escape {
            toggle_menu_esc();
            glib::Propagation::Stop
        } else {
            glib::Propagation::Proceed
        }
    });
    window.add_controller(controller);

    window.present();
    
    let provider = gtk::CssProvider::new();
    provider.load_from_string("
        .main-window { background: transparent; }
        .theme-preview {
            border-radius: 40px;
            overflow: hidden;
        }
        .theme-preview image {
            border-radius: 40px;
        }
        .theme-title {
            font-size: 24px;
            font-weight: 900;
            color: #d2851d;
            text-shadow: 0 2px 4px rgba(0,0,0,0.2);
        }
        .menu-overlay {
            background: rgba(255, 240, 200, 0.95);
            border-radius: 32px;
            border: 4px solid #d2851d;
            padding: 40px;
            box-shadow: 0 0 60px rgba(0,0,0,0.5);
        }
        .menu-header { font-size: 28px; font-weight: 900; color: #d2851d; }
        .credits-text { color: #5c3d1e; font-weight: bold; }
        .revert-pill {
            background: #f38ba8; color: white; padding: 12px; border-radius: 20px;
            font-weight: 900; border: none;
        }
        .nav-btn-pill {
            background: #d2851d; color: white; border-radius: 15px; padding: 6px;
        }
        button { background: none; border: none; box-shadow: none; padding: 0; }
        button:hover { filter: brightness(1.1); }
        button:active { transform: scale(0.95); }
    ");
    gtk::style_context_add_provider_for_display(
        &gtk::gdk::Display::default().expect("Could not connect to a display."),
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}

fn create_svg_button(asset_name: &str, width: i32, height: i32) -> gtk::Button {
    let btn = gtk::Button::new();
    let img = gtk::Image::from_file(get_asset(asset_name));
    img.set_pixel_size(-1); // Use natural size or scale
    img.set_width_request(width);
    img.set_height_request(height);
    btn.set_child(Some(&img));
    btn
}
