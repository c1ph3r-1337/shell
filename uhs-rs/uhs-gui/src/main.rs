use gtk4 as gtk;
use gtk::prelude::*;
use libadwaita as adw;
use gtk4_layer_shell::{Layer, LayerShell, Edge};
use std::rc::Rc;
use std::cell::RefCell;
use uhs_core::*;

// SCALE FACTOR: 0.625 (900/1440)
const CANVAS_WIDTH: i32 = 900;
const CANVAS_HEIGHT: i32 = 600;
const ASSETS_PATH: &str = "/home/harry/Projects/shell/uhs-rs/uhs-gui/src/images/svgs";

fn main() {
    let application = adw::Application::builder()
        .application_id("com.github.c1ph3r.uhs-gui")
        .build();

    application.connect_activate(build_ui);
    application.run();
}

fn get_svg(name: &str) -> String {
    format!("{}/{}.svg", ASSETS_PATH, name)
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

    window.init_layer_shell();
    window.set_layer(Layer::Overlay);
    window.set_keyboard_mode(gtk4_layer_shell::KeyboardMode::OnDemand);
    window.set_anchor(Edge::Top, false);
    window.set_anchor(Edge::Bottom, false);
    window.set_anchor(Edge::Left, false);
    window.set_anchor(Edge::Right, false);

    let root_overlay = gtk::Overlay::new();
    let fixed_canvas = gtk::Fixed::new();
    fixed_canvas.set_size_request(CANVAS_WIDTH, CANVAS_HEIGHT);

    // --- EXACT ATOMIC ASSEMBLY ---
    
    // 1. Border Frame
    let border_frame = gtk::Picture::for_filename(get_svg("border"));
    border_frame.set_size_request(CANVAS_WIDTH, CANVAS_HEIGHT);
    fixed_canvas.put(&border_frame, 0.0, 0.0);

    // 2. Conch Shell Decoration
    let conch_shell = gtk::Picture::for_filename(get_svg("shell"));
    conch_shell.set_size_request(180, 180);
    fixed_canvas.put(&conch_shell, 720.0, 360.0);

    // 3. Interactive Buttons (Extracted from master SVG coordinates)
    
    // MENU
    let menu_btn = create_atomic_button("menu", 120, 50);
    fixed_canvas.put(&menu_btn, 280.0, 155.0);

    // PREV
    let prev_btn = create_atomic_button("left", 50, 50);
    fixed_canvas.put(&prev_btn, 450.0, 158.0);

    // NEXT
    let next_btn = create_atomic_button("right", 50, 50);
    fixed_canvas.put(&next_btn, 535.0, 158.0);

    // APPLY
    let apply_btn = create_atomic_button("apply", 140, 55);
    fixed_canvas.put(&apply_btn, 680.0, 153.0);

    // CLOSE
    let close_btn = create_atomic_button("close-button", 45, 70);
    fixed_canvas.put(&close_btn, 698.0, 32.0);

    // --- CONTENT AREA ---
    let content_container = gtk::Box::new(gtk::Orientation::Vertical, 5);
    content_container.set_size_request(450, 340);
    content_container.set_halign(gtk::Align::Center);
    
    let preview_frame = gtk::Box::new(gtk::Orientation::Vertical, 0);
    preview_frame.add_css_class("rounded-preview");
    let preview_image = gtk::Image::new();
    preview_image.set_pixel_size(320);
    preview_frame.append(&preview_image);
    
    let theme_display = gtk::Label::new(None);
    theme_display.add_css_class("theme-name-label");

    content_container.append(&preview_frame);
    content_container.append(&theme_display);
    
    fixed_canvas.put(&content_container, 225.0, 230.0);

    // --- Menu Popup ---
    let menu_panel = gtk::Box::new(gtk::Orientation::Vertical, 20);
    menu_panel.add_css_class("menu-panel");
    menu_panel.set_valign(gtk::Align::Center);
    menu_panel.set_halign(gtk::Align::Center);
    menu_panel.set_width_request(400);
    menu_panel.set_height_request(320);
    menu_panel.set_visible(false);

    let menu_title = gtk::Label::builder().label("UHS SETTINGS").css_classes(["menu-title"]).build();
    let credits = gtk::Label::new(Some("Created by c1ph3r-1337\nRust Core v1.0"));
    credits.add_css_class("credits");
    credits.set_justify(gtk::Justification::Center);
    let revert_btn = gtk::Button::with_label("REVERT TO LAST THEME");
    revert_btn.add_css_class("revert-action");
    let close_menu_btn = gtk::Button::with_label("CLOSE");
    close_menu_btn.add_css_class("menu-close-action");

    menu_panel.append(&menu_title);
    menu_panel.append(&credits);
    menu_panel.append(&revert_btn);
    menu_panel.append(&close_menu_btn);

    root_overlay.set_child(Some(&fixed_canvas));
    root_overlay.add_overlay(&menu_panel);
    
    window.set_child(Some(&root_overlay));

    // Logic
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
        { let mut idx = current_index_prev.borrow_mut(); if *idx == 0 { *idx = names_len - 1; } else { *idx -= 1; } }
        update_ui_prev();
    });

    let update_ui_next = update_ui.clone();
    let current_index_next = current_index.clone();
    next_btn.connect_clicked(move |_| {
        { let mut idx = current_index_next.borrow_mut(); *idx = (*idx + 1) % names_len; }
        update_ui_next();
    });

    let current_index_apply = current_index.clone();
    let theme_names_apply = theme_names.clone();
    let paths_apply = paths.clone();
    apply_btn.connect_clicked(move |_| {
        let idx = *current_index_apply.borrow();
        let selected_theme = &theme_names_apply[idx];
        if let Err(e) = switch_to(&paths_apply, selected_theme, false, true, true) {
            eprintln!("Error: {}", e);
        }
    });

    close_btn.connect_clicked(move |w| { w.root().and_downcast::<gtk::Window>().unwrap().close(); });

    let menu_panel_toggle = menu_panel.clone();
    let toggle_menu = move || { let is_visible = menu_panel_toggle.get_visible(); menu_panel_toggle.set_visible(!is_visible); };
    let toggle_menu_btn = toggle_menu.clone();
    menu_btn.connect_clicked(move |_| toggle_menu_btn());
    let toggle_menu_close = toggle_menu.clone();
    close_menu_btn.connect_clicked(move |_| toggle_menu_close());

    let toggle_menu_esc = toggle_menu.clone();
    let controller = gtk::EventControllerKey::new();
    controller.connect_key_pressed(move |_, key, _, _| {
        if key == gtk::gdk::Key::Escape { toggle_menu_esc(); glib::Propagation::Stop } else { glib::Propagation::Proceed }
    });
    window.add_controller(controller);

    window.present();
    
    let provider = gtk::CssProvider::new();
    provider.load_from_string("
        .main-window { background: transparent; }
        
        button {
            background: none;
            border: none;
            box-shadow: none;
            padding: 0;
            margin: 0;
            transition: transform 0.1s ease-out;
        }
        button:hover { filter: brightness(1.1); }
        button:active {
            transform: scale(0.85); /* ZOOM OUT CLICK ANIMATION */
        }

        .rounded-preview {
            border-radius: 48px;
            background: none; 
        }
        .rounded-preview image {
            border-radius: 48px;
        }

        .theme-name-label {
            font-size: 24px;
            font-weight: 900;
            color: #d2851d;
            margin-top: 5px;
        }

        .menu-panel {
            background: rgba(255, 245, 220, 0.98);
            border-radius: 32px;
            border: 4px solid #d2851d;
            padding: 40px;
            box-shadow: 0 0 80px rgba(0,0,0,0.6);
        }
        .menu-title { font-size: 28px; font-weight: 900; color: #d2851d; }
        .credits { font-size: 18px; color: #5c3d1e; font-weight: bold; }
        .revert-action {
            background: #f38ba8; color: white; padding: 10px 20px; border-radius: 20px;
            font-weight: 900; border: none; margin-top: 15px;
        }
        .menu-close-action {
            background: #d2851d; color: white; border-radius: 15px; padding: 8px 15px;
            font-weight: bold; margin-top: 10px;
        }
    ");
    gtk::style_context_add_provider_for_display(
        &gtk::gdk::Display::default().expect("Could not connect to a display."),
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}

fn create_atomic_button(name: &str, width: i32, height: i32) -> gtk::Button {
    let btn = gtk::Button::new();
    let pic = gtk::Picture::for_filename(format!("{}/{}.svg", ASSETS_PATH, name));
    pic.set_size_request(width, height);
    btn.set_child(Some(&pic));
    btn
}
