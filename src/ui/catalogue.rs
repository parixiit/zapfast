//! Minimal WhatsApp Business Catalogue viewer panel.

use crate::model::CatalogProduct;

/// UI state for the open business catalogue overlay.
#[derive(Clone, Debug, Default)]
pub struct CatalogueState {
    pub jid: String,
    pub display_name: String,
    pub loading: bool,
    pub error: Option<String>,
    pub products: Vec<CatalogProduct>,
    pub after_cursor: Option<String>,
    pub selected: Option<usize>,
}

impl CatalogueState {
    pub fn open(jid: String, display_name: String) -> Self {
        Self {
            jid,
            display_name,
            loading: true,
            error: None,
            products: Vec::new(),
            after_cursor: None,
            selected: None,
        }
    }
}

/// Actions emitted by the catalogue overlay.
pub enum CatalogueAction {
    Close,
    MessageBusiness(String),
    LoadMore { jid: String, after: String },
    OpenUrl(String),
}

/// Draws the catalogue modal when open, returning any user action.
pub fn show(ctx: &egui::Context, state: &mut CatalogueState) -> Option<CatalogueAction> {
    let mut action = None;
    let mut open = true;
    let title = if state.display_name.is_empty() {
        format!("Catalogue — {}", state.jid)
    } else {
        format!("Catalogue — {}", state.display_name)
    };

    egui::Window::new(title)
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .default_size([460.0, 560.0])
        .min_width(340.0)
        .min_height(320.0)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            // Business header bar
            ui.horizontal(|ui| {
                if let Some(_idx) = state.selected {
                    if ui.button("← Back").clicked() {
                        state.selected = None;
                    }
                } else {
                    ui.label(egui::RichText::new(&state.jid).weak().small());
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Message business").clicked() {
                        action = Some(CatalogueAction::MessageBusiness(state.jid.clone()));
                    }
                });
            });
            ui.separator();

            if let Some(idx) = state.selected {
                if let Some(product) = state.products.get(idx) {
                    show_detail(ui, product, &mut action);
                } else {
                    state.selected = None;
                }
                return;
            }

            if state.loading && state.products.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(24.0);
                    ui.spinner();
                    ui.add_space(8.0);
                    ui.label("Loading catalogue…");
                });
                return;
            }

            if let Some(error) = &state.error {
                ui.add_space(8.0);
                ui.colored_label(ui.visuals().error_fg_color, error);
                ui.add_space(8.0);
            }

            if state.products.is_empty() {
                if state.error.is_none() {
                    ui.vertical_centered(|ui| {
                        ui.add_space(24.0);
                        ui.label(egui::RichText::new("No products in this catalogue.").weak());
                    });
                }
                return;
            }

            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for (idx, product) in state.products.iter().enumerate() {
                        let resp = egui::Frame::group(ui.style())
                            .inner_margin(egui::Margin::same(10))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    // Thumbnail placeholder / image
                                    if let Some(url) = &product.image_url {
                                        let image = egui::Image::new(url.as_str())
                                            .fit_to_exact_size(egui::vec2(56.0, 56.0))
                                            .corner_radius(6.0);
                                        ui.add(image);
                                    } else {
                                        let (rect, _) = ui.allocate_exact_size(
                                            egui::vec2(56.0, 56.0),
                                            egui::Sense::hover(),
                                        );
                                        ui.painter().rect_filled(
                                            rect,
                                            6.0,
                                            ui.visuals().faint_bg_color,
                                        );
                                    }
                                    ui.vertical(|ui| {
                                        ui.label(egui::RichText::new(&product.name).strong());
                                        if let Some(price) = product.formatted_price() {
                                            ui.label(price);
                                        }
                                        if let Some(avail) = &product.availability {
                                            ui.label(
                                                egui::RichText::new(avail.replace('_', " "))
                                                    .weak()
                                                    .small(),
                                            );
                                        }
                                    });
                                });
                            })
                            .response
                            .interact(egui::Sense::click());
                        if resp.clicked() {
                            state.selected = Some(idx);
                        }
                        ui.add_space(4.0);
                    }

                    if let Some(cursor) = &state.after_cursor {
                        ui.add_space(8.0);
                        ui.vertical_centered(|ui| {
                            if state.loading {
                                ui.spinner();
                            } else if ui.button("Load more").clicked() {
                                state.loading = true;
                                action = Some(CatalogueAction::LoadMore {
                                    jid: state.jid.clone(),
                                    after: cursor.clone(),
                                });
                            }
                        });
                    }
                });
        });

    if !open {
        action = Some(CatalogueAction::Close);
    }
    action
}

fn show_detail(ui: &mut egui::Ui, product: &CatalogProduct, action: &mut Option<CatalogueAction>) {
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if let Some(url) = &product.image_url {
                let image = egui::Image::new(url.as_str())
                    .max_width(ui.available_width())
                    .max_height(240.0)
                    .corner_radius(8.0);
                ui.vertical_centered(|ui| {
                    ui.add(image);
                });
                ui.add_space(8.0);
            }
            ui.heading(&product.name);
            if let Some(price) = product.formatted_price() {
                ui.label(egui::RichText::new(price).size(16.0).strong());
            }
            if let Some(avail) = &product.availability {
                ui.label(
                    egui::RichText::new(avail.replace('_', " "))
                        .weak()
                        .small(),
                );
            }
            if let Some(desc) = product.description.as_deref().filter(|d| !d.is_empty()) {
                ui.add_space(8.0);
                ui.label(desc);
            }
            if let Some(url) = product.url.as_deref().filter(|u| !u.is_empty()) {
                ui.add_space(10.0);
                if ui.button("Open product link").clicked() {
                    *action = Some(CatalogueAction::OpenUrl(url.to_owned()));
                }
            }
        });
}
