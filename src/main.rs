use eframe::egui;

const BRAND_EMERALD: egui::Color32 = egui::Color32::from_rgb(13, 110, 63);
const BRAND_TEAL: egui::Color32 = egui::Color32::from_rgb(0, 150, 136);
const BRAND_NAVY: egui::Color32 = egui::Color32::from_rgb(15, 37, 55);
const BRAND_WHITE: egui::Color32 = egui::Color32::WHITE;
const BRAND_BACKGROUND: egui::Color32 = egui::Color32::from_rgb(244, 249, 246);
const BRAND_MINT: egui::Color32 = egui::Color32::from_rgb(231, 243, 237);
const BRAND_BORDER: egui::Color32 = egui::Color32::from_rgb(203, 222, 211);
const BRAND_MUTED: egui::Color32 = egui::Color32::from_rgb(83, 105, 115);
const CARD_GENERAL: egui::Color32 = egui::Color32::from_rgb(231, 243, 237);
const CARD_CHECKIN: egui::Color32 = egui::Color32::from_rgb(226, 243, 241);
const CARD_BPJS: egui::Color32 = egui::Color32::from_rgb(233, 239, 247);
const CARD_QUEUE: egui::Color32 = egui::Color32::from_rgb(255, 246, 224);
const BRAND_GOLD: egui::Color32 = egui::Color32::from_rgb(174, 129, 42);
const BRAND_RED: egui::Color32 = egui::Color32::from_rgb(176, 32, 45);

fn font_bold(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("bold".into()))
}

fn font_medium(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("medium".into()))
}

fn configure_brand_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "montserrat-regular".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/Montserrat-Regular.ttf"))
            .into(),
    );
    fonts.font_data.insert(
        "montserrat-medium".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/Montserrat-Medium.ttf")).into(),
    );
    fonts.font_data.insert(
        "montserrat-bold".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/Montserrat-Bold.ttf")).into(),
    );

    if let Some(proportional) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
        proportional.insert(0, "montserrat-regular".to_owned());
    }

    let mut fallback = fonts
        .families
        .get(&egui::FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    fallback.retain(|name| name != "montserrat-regular");

    let mut medium_family = vec!["montserrat-medium".to_owned()];
    medium_family.extend(fallback.clone());
    fonts
        .families
        .insert(egui::FontFamily::Name("medium".into()), medium_family);

    let mut bold_family = vec!["montserrat-bold".to_owned()];
    bold_family.extend(fallback);
    fonts
        .families
        .insert(egui::FontFamily::Name("bold".into()), bold_family);

    ctx.set_fonts(fonts);
}

fn load_brand_logo() -> image::ImageResult<image::RgbaImage> {
    let logo = image::load_from_memory(include_bytes!(
        "../assets/yrsi-kswi-jabar-logo.png"
    ))?;
    Ok(logo
        .crop_imm(268, 194, 488, 488)
        .resize_exact(256, 256, image::imageops::FilterType::Lanczos3)
        .to_rgba8())
}

fn load_background_image() -> image::ImageResult<image::RgbaImage> {
    let image = image::load_from_memory(include_bytes!("../assets/app-background.png"))?;
    Ok(image.to_rgba8())
}

fn paint_background_cover(
    painter: &egui::Painter,
    rect: egui::Rect,
    texture: &egui::TextureHandle,
) {
    let tex_size = texture.size_vec2();
    let rect_aspect = rect.width() / rect.height().max(1.0);
    let tex_aspect = tex_size.x / tex_size.y.max(1.0);
    let uv = if rect_aspect > tex_aspect {
        let visible_h = tex_aspect / rect_aspect;
        let margin = (1.0 - visible_h) * 0.5;
        egui::Rect::from_min_max(egui::pos2(0.0, margin), egui::pos2(1.0, 1.0 - margin))
    } else {
        let visible_w = rect_aspect / tex_aspect;
        let margin = (1.0 - visible_w) * 0.5;
        egui::Rect::from_min_max(egui::pos2(margin, 0.0), egui::pos2(1.0 - margin, 1.0))
    };
    painter.image(texture.id(), rect, uv, egui::Color32::WHITE);
    // Lapisan lembut agar teks gelap tetap terbaca jelas di atas motif latar.
    painter.rect_filled(
        rect,
        0.0,
        egui::Color32::from_rgba_unmultiplied(244, 249, 246, 95),
    );
}

#[allow(unsafe_code)]
mod frista;

fn main() -> eframe::Result<()> {
    // Mode uji langsung (nomor tidak dicetak ke stdout/stderr):
    //   apm-kiosk --fill-frista <nomor>          isi kolom saja
    //   apm-kiosk --fill-frista-capture <nomor>  isi kolom, lalu tekan
    //                                            "Ambil Foto" saat aktif
    //   apm-kiosk --check-frista-button          cek status tombol saja
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.is_empty() {
        if args.len() == 1 && args[0] == "--frista-login" {
            return match frista::open_and_login_frista() {
                Ok(()) => {
                    println!("OK: Frista terbuka dan sudah login.");
                    Ok(())
                }
                Err(e) => {
                    eprintln!("Gagal login Frista: {e}");
                    std::process::exit(1);
                }
            };
        }
        if args.len() == 1 && args[0] == "--check-frista-button" {
            return match frista::ambil_foto_button_active() {
                Ok(true) => {
                    println!("OK: tombol Ambil Foto aktif.");
                    Ok(())
                }
                Ok(false) => {
                    println!("Tombol Ambil Foto belum aktif.");
                    Ok(())
                }
                Err(e) => {
                    eprintln!("Gagal memeriksa Frista: {e}");
                    std::process::exit(1);
                }
            };
        }
        if args.len() == 2 && args[0] == "--fill-frista" {
            return match frista::fill_bpjs_number(&args[1]) {
                Ok(()) => {
                    println!("OK: kolom No. BPJS di Frista sudah diisi.");
                    Ok(())
                }
                Err(e) => {
                    eprintln!("Gagal mengisi Frista: {e}");
                    std::process::exit(1);
                }
            };
        }
        if args.len() == 2 && args[0] == "--fill-frista-capture" {
            let started = std::time::Instant::now();
            let mut progress = |message: &str| {
                eprintln!("[{:6.1}s] {message}", started.elapsed().as_secs_f32());
            };
            return match frista::fill_bpjs_number_and_capture_with_progress(&args[1], &mut progress)
            {
                Ok(()) => {
                    println!("OK: kolom No. BPJS diisi, tombol Ambil Foto dan Cari ditekan.");
                    Ok(())
                }
                Err(e) => {
                    eprintln!("Gagal: {e}");
                    std::process::exit(1);
                }
            };
        }
        eprintln!(
            "Penggunaan: apm-kiosk [--frista-login | --fill-frista <nomor> | --fill-frista-capture <nomor> | --check-frista-button]"
        );
        std::process::exit(2);
    }
    let logo = match load_brand_logo() {
        Ok(logo) => logo,
        Err(error) => {
            eprintln!("Gagal memuat logo aplikasi dari aset PNG: {error}");
            std::process::exit(1);
        }
    };
    let background = match load_background_image() {
        Ok(image) => image,
        Err(error) => {
            eprintln!("Gagal memuat background aplikasi dari aset PNG: {error}");
            std::process::exit(1);
        }
    };
    let bg_width = background.width();
    let bg_height = background.height();
    let bg_rgba = background.into_raw();
    let logo_width = logo.width();
    let logo_height = logo.height();
    let logo_rgba = logo.into_raw();
    let icon_data = egui::IconData {
        rgba: logo_rgba.clone(),
        width: logo_width,
        height: logo_height,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([700.0, 520.0])
            .with_icon(std::sync::Arc::new(icon_data)),
        ..Default::default()
    };

    eframe::run_native(
        "APM - Pendaftaran Mandiri",
        options,
        Box::new(move |creation_context| {
            // Mode terang saja dengan font besar untuk pengguna lanjut usia.
            let mut style = egui::Style::default();
            let mut visuals = egui::Visuals::light();
            visuals.override_text_color = Some(BRAND_NAVY);
            visuals.panel_fill = BRAND_BACKGROUND;
            visuals.window_fill = BRAND_WHITE;
            visuals.faint_bg_color = BRAND_MINT;
            visuals.extreme_bg_color = BRAND_WHITE;
            visuals.code_bg_color = BRAND_MINT;
            visuals.hyperlink_color = BRAND_TEAL;
            visuals.selection.bg_fill = BRAND_TEAL;
            visuals.selection.stroke = egui::Stroke::new(1.0_f32, BRAND_WHITE);
            visuals.widgets.noninteractive.fg_stroke.color = BRAND_NAVY;
            visuals.widgets.inactive.bg_fill = BRAND_WHITE;
            visuals.widgets.inactive.weak_bg_fill = BRAND_BACKGROUND;
            visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, BRAND_BORDER);
            visuals.widgets.inactive.fg_stroke.color = BRAND_NAVY;
            visuals.widgets.hovered.bg_fill = BRAND_MINT;
            visuals.widgets.hovered.weak_bg_fill = BRAND_MINT;
            visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.5_f32, BRAND_TEAL);
            visuals.widgets.hovered.fg_stroke.color = BRAND_NAVY;
            visuals.widgets.active.bg_fill = BRAND_EMERALD;
            visuals.widgets.active.weak_bg_fill = BRAND_EMERALD;
            visuals.widgets.active.bg_stroke = egui::Stroke::new(1.5_f32, BRAND_EMERALD);
            visuals.widgets.active.fg_stroke.color = BRAND_WHITE;
            visuals.widgets.open.bg_fill = BRAND_MINT;
            visuals.widgets.open.weak_bg_fill = BRAND_MINT;
            visuals.widgets.open.bg_stroke = egui::Stroke::new(1.0_f32, BRAND_TEAL);
            visuals.widgets.open.fg_stroke.color = BRAND_NAVY;
            style.visuals = visuals;
            style
                .text_styles
                .insert(egui::TextStyle::Heading, font_bold(36.0));
            style
                .text_styles
                .insert(egui::TextStyle::Body, egui::FontId::proportional(22.0));
            style
                .text_styles
                .insert(egui::TextStyle::Button, font_bold(22.0));
            style
                .text_styles
                .insert(egui::TextStyle::Monospace, egui::FontId::proportional(20.0));
            style
                .text_styles
                .insert(egui::TextStyle::Small, egui::FontId::proportional(16.0));
            style.spacing.item_spacing = egui::vec2(10.0, 8.0);
            style.spacing.button_padding = egui::vec2(18.0, 12.0);
            style.spacing.interact_size.y = 36.0;
            configure_brand_fonts(&creation_context.egui_ctx);
            creation_context.egui_ctx.set_style(style);
            let logo_image = egui::ColorImage::from_rgba_unmultiplied(
                [logo_width as usize, logo_height as usize],
                &logo_rgba,
            );
            let logo_texture = creation_context.egui_ctx.load_texture(
                "yrsi-kswi-jabar-logo",
                logo_image,
                egui::TextureOptions::LINEAR,
            );
            let bg_image = egui::ColorImage::from_rgba_unmultiplied(
                [bg_width as usize, bg_height as usize],
                &bg_rgba,
            );
            let bg_texture = creation_context.egui_ctx.load_texture(
                "app-background",
                bg_image,
                egui::TextureOptions::LINEAR,
            );
            Ok(Box::new(ApmApp {
                brand_logo: Some(logo_texture),
                background_image: Some(bg_texture),
                ..Default::default()
            }))
        }),
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CoverageType {
    General,
    Insurance,
    Bpjs,
}

impl CoverageType {
    fn label(self) -> &'static str {
        match self {
            Self::General => "Pasien umum",
            Self::Insurance => "Asuransi",
            Self::Bpjs => "BPJS / JKN",
        }
    }

    fn identifier_label(self) -> &'static str {
        match self {
            Self::General => "NIK atau nomor rekam medis",
            Self::Insurance => "NIK atau nomor kepesertaan",
            Self::Bpjs => "No. Kartu BPJS / NIK (KTP)",
        }
    }
}

#[derive(Default)]
enum Screen {
    #[default]
    Welcome,
    Identify,
    FristaProcess,
    Success,
    CheckQueue,
    IntegrationUnavailable,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum FlowKind {
    #[default]
    CheckinBpjs,
    CheckinGeneral,
    DaftarUmum,
    CekNomorUrut,
}

const CHECKIN_BPJS_STEPS: [&str; 3] = ["Check-in", "Verifikasi Wajah", "Selesai"];
const CHECKIN_GENERAL_STEPS: [&str; 2] = ["Check-in", "Selesai"];
const DAFTAR_STEPS: [&str; 2] = ["Isi Identitas", "Konfirmasi"];
const QUEUE_STEPS: [&str; 2] = ["Masukkan Nomor", "Hasil"];

/// Langkah stepper yang ditampilkan untuk keadaan saat ini, bila ada.
fn stepper_state(
    flow: FlowKind,
    screen: &Screen,
    coverage: Option<CoverageType>,
    queue_checked: bool,
) -> Option<(&'static [&'static str], usize)> {
    match screen {
        Screen::Welcome => None,
        Screen::Identify => match (flow, coverage) {
            (_, Some(CoverageType::Bpjs)) => Some((&CHECKIN_BPJS_STEPS, 0)),
            (FlowKind::DaftarUmum, _) => Some((&DAFTAR_STEPS, 0)),
            _ => Some((&CHECKIN_GENERAL_STEPS, 0)),
        },
        Screen::FristaProcess => Some((&CHECKIN_BPJS_STEPS, 1)),
        Screen::Success => Some((&CHECKIN_BPJS_STEPS, 2)),
        Screen::CheckQueue => Some((&QUEUE_STEPS, usize::from(queue_checked))),
        Screen::IntegrationUnavailable => match (flow, coverage) {
            (_, Some(CoverageType::Bpjs)) => Some((&CHECKIN_BPJS_STEPS, 1)),
            (FlowKind::DaftarUmum, _) => Some((&DAFTAR_STEPS, 1)),
            (FlowKind::CheckinGeneral, _) => Some((&CHECKIN_GENERAL_STEPS, 1)),
            _ => None,
        },
    }
}

/// Lebar card agar dua card muat dalam satu baris dan tetap terpusat.
fn card_width(available_width: f32) -> f32 {
    ((available_width - 12.0) / 2.0).clamp(220.0, 420.0)
}

fn menu_card(
    ui: &mut egui::Ui,
    width: f32,
    title: &str,
    description: &str,
    fill: egui::Color32,
    accent: egui::Color32,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 170.0), egui::Sense::click());
    let stroke_width = if response.hovered() { 2.5_f32 } else { 1.0_f32 };
    ui.painter().rect_filled(rect, 18.0, fill);
    ui.painter().rect_stroke(
        rect,
        18.0,
        egui::Stroke::new(stroke_width, accent),
        egui::StrokeKind::Inside,
    );
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(rect.shrink(16.0))
            .layout(egui::Layout::top_down(egui::Align::Center)),
        |ui| {
            ui.add_space(20.0);
            ui.label(
                egui::RichText::new(title)
                    .font(font_bold(21.0))
                    .color(BRAND_NAVY),
            );
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new(description)
                    .font(font_medium(16.0))
                    .color(BRAND_MUTED),
            );
        },
    );
    response.clicked()
}

fn numeric_keypad(ui: &mut egui::Ui, value: &mut String) -> bool {
    let mut changed = false;
    egui::Grid::new(ui.make_persistent_id("numeric-keypad"))
        .spacing(egui::vec2(6.0, 6.0))
        .show(ui, |ui| {
            for row in [
                ["1", "2", "3"],
                ["4", "5", "6"],
                ["7", "8", "9"],
                ["CLEAR", "0", "BACKSPACE"],
            ] {
                for key in row {
                    let button_text = if matches!(key, "CLEAR" | "BACKSPACE") {
                        ""
                    } else {
                        key
                    };
                    let response = ui.add_sized(
                        [56.0, 42.0],
                        egui::Button::new(egui::RichText::new(button_text).size(20.0))
                            .fill(BRAND_WHITE)
                            .stroke(egui::Stroke::new(1.0_f32, BRAND_BORDER)),
                    );
                    let response = match key {
                        "CLEAR" => response.on_hover_text("Hapus semua angka"),
                        "BACKSPACE" => response.on_hover_text("Hapus satu angka"),
                        _ => response,
                    };

                    if matches!(key, "CLEAR" | "BACKSPACE") {
                        let center = response.rect.center();
                        let stroke = egui::Stroke::new(2.0_f32, BRAND_NAVY);
                        if key == "CLEAR" {
                            ui.painter().circle_stroke(center, 8.0, stroke);
                            ui.painter().line_segment(
                                [
                                    egui::pos2(center.x - 3.0, center.y - 3.0),
                                    egui::pos2(center.x + 3.0, center.y + 3.0),
                                ],
                                stroke,
                            );
                            ui.painter().line_segment(
                                [
                                    egui::pos2(center.x + 3.0, center.y - 3.0),
                                    egui::pos2(center.x - 3.0, center.y + 3.0),
                                ],
                                stroke,
                            );
                        } else {
                            let points = [
                                egui::pos2(center.x - 9.0, center.y),
                                egui::pos2(center.x - 3.0, center.y - 7.0),
                                egui::pos2(center.x + 9.0, center.y - 7.0),
                                egui::pos2(center.x + 9.0, center.y + 7.0),
                                egui::pos2(center.x - 3.0, center.y + 7.0),
                                egui::pos2(center.x - 9.0, center.y),
                            ];
                            ui.painter().add(egui::Shape::line(points.to_vec(), stroke));
                            ui.painter().line_segment(
                                [
                                    egui::pos2(center.x - 1.0, center.y - 3.0),
                                    egui::pos2(center.x + 5.0, center.y + 3.0),
                                ],
                                stroke,
                            );
                            ui.painter().line_segment(
                                [
                                    egui::pos2(center.x + 5.0, center.y - 3.0),
                                    egui::pos2(center.x - 1.0, center.y + 3.0),
                                ],
                                stroke,
                            );
                        }
                    }

                    if response.clicked() {
                        match key {
                            "CLEAR" => {
                                changed |= !value.is_empty();
                                value.clear();
                            }
                            "BACKSPACE" => changed |= value.pop().is_some(),
                            digit => {
                                value.push_str(digit);
                                changed = true;
                            }
                        }
                    }
                }
                ui.end_row();
            }
        });
    changed
}

fn navigation_buttons(
    ui: &mut egui::Ui,
    primary_label: &str,
    primary_enabled: bool,
) -> (bool, bool) {
    let button_width = 220.0;
    let button_height = 60.0;
    let gap = 20.0;
    let row_width = button_width * 2.0 + gap;
    let padding = ((ui.available_width() - row_width) / 2.0).max(0.0);

    ui.horizontal(|ui| {
        ui.add_space(padding);
        let back_clicked = ui
            .add_sized(
                [button_width, button_height],
                egui::Button::new(
                    egui::RichText::new("<  Kembali ke menu")
                        .font(font_bold(20.0))
                        .color(BRAND_NAVY),
                )
                .fill(BRAND_MINT)
                .stroke(egui::Stroke::new(1.5_f32, BRAND_TEAL)),
            )
            .clicked();
        ui.add_space(gap);
        let primary_fill = if primary_enabled {
            BRAND_EMERALD
        } else {
            BRAND_BACKGROUND
        };
        let primary_text = if primary_enabled {
            BRAND_WHITE
        } else {
            BRAND_MUTED
        };
        let primary_clicked = ui
            .add_enabled(
                primary_enabled,
                egui::Button::new(
                    egui::RichText::new(primary_label)
                        .font(font_bold(20.0))
                        .color(primary_text),
                )
                .min_size(egui::vec2(button_width, button_height))
                .fill(primary_fill)
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    if primary_enabled {
                        BRAND_EMERALD
                    } else {
                        BRAND_BORDER
                    },
                )),
            )
            .clicked();
        (back_clicked, primary_clicked)
    })
    .inner
}

/// Indikator lingkaran satu langkah stepper: centang bila selesai,
/// nomor bila berlangsung/belum mulai. Digambar manual pada titik
/// tengah yang diberikan agar lebar kolom langkah terkontrol.
fn paint_step_indicator(
    painter: &egui::Painter,
    center: egui::Pos2,
    done: bool,
    active: bool,
    number: usize,
) {
    let fill = if done {
        BRAND_EMERALD
    } else if active {
        BRAND_TEAL
    } else {
        BRAND_BORDER
    };
    painter.circle_filled(center, 22.0, fill);
    if done {
        let stroke = egui::Stroke::new(4.0_f32, egui::Color32::WHITE);
        painter.line_segment(
            [
                egui::pos2(center.x - 10.0, center.y + 1.0),
                egui::pos2(center.x - 3.0, center.y + 8.0),
            ],
            stroke,
        );
        painter.line_segment(
            [
                egui::pos2(center.x - 3.0, center.y + 8.0),
                egui::pos2(center.x + 11.0, center.y - 9.0),
            ],
            stroke,
        );
    } else {
        painter.text(
            center,
            egui::Align2::CENTER_CENTER,
            number.to_string(),
            font_bold(20.0),
            if active { BRAND_WHITE } else { BRAND_MUTED },
        );
    }
}

/// Peristiwa dari thread otomatisasi Frista ke UI.
enum FristaEvent {
    Progress(String),
    Done,
    Failed(String),
}

#[derive(Default)]
struct ApmApp {
    brand_logo: Option<egui::TextureHandle>,
    background_image: Option<egui::TextureHandle>,
    screen: Screen,
    coverage: Option<CoverageType>,
    patient_identifier: String,
    validation_error: Option<String>,
    status_message: Option<String>,
    frista_rx: Option<std::sync::mpsc::Receiver<FristaEvent>>,
    process_step: String,
    frista_embedded: bool,
    flow: FlowKind,
    queue_number: String,
    queue_checked: bool,
    maximized_by_embed: bool,
    focus_input: bool,
}

impl ApmApp {
    fn choose_coverage(&mut self, coverage: CoverageType, flow: FlowKind) {
        self.coverage = Some(coverage);
        self.flow = flow;
        self.patient_identifier.clear();
        self.validation_error = None;
        self.focus_input = true;
        self.screen = Screen::Identify;
    }

    fn check_queue(&mut self) {
        if self.queue_number.trim().is_empty() {
            self.validation_error = Some("Nomor urut poli wajib diisi.".to_owned());
            self.queue_checked = false;
        } else {
            self.validation_error = None;
            self.queue_checked = true;
        }
    }

    fn submit_identifier(&mut self) {
        self.submit_identifier_with(|number, progress| {
            frista::fill_bpjs_number_and_capture_with_progress(number, progress)
                .map_err(|e| e.to_string())
        });
    }

    fn submit_identifier_with(
        &mut self,
        fill_frista: impl FnOnce(&str, &mut dyn FnMut(&str)) -> Result<(), String> + Send + 'static,
    ) {
        if let Err(message) = validate_identifier(&self.patient_identifier) {
            self.validation_error = Some(message.to_owned());
            return;
        }

        let coverage = self.coverage;
        if coverage == Some(CoverageType::Bpjs) {
            if let Err(e) = frista::validate_bpjs_number(&self.patient_identifier) {
                self.validation_error = Some(e.to_string());
                return;
            }
        }

        let identifier = self.patient_identifier.trim().to_owned();
        self.patient_identifier.clear();
        self.validation_error = None;
        self.status_message = None;

        if coverage == Some(CoverageType::Bpjs) {
            // Otomatisasi Frista berjalan di thread latar agar UI tetap
            // responsif; kemajuannya ditampilkan di layar proses.
            let (tx, rx) = std::sync::mpsc::channel::<FristaEvent>();
            self.frista_rx = Some(rx);
            self.process_step = "Mempersiapkan Frista...".to_owned();
            self.screen = Screen::FristaProcess;
            std::thread::spawn(move || {
                let mut progress = |message: &str| {
                    let _ = tx.send(FristaEvent::Progress(message.to_owned()));
                };
                let event = match fill_frista(&identifier, &mut progress) {
                    Ok(()) => FristaEvent::Done,
                    Err(reason) => FristaEvent::Failed(reason),
                };
                let _ = tx.send(event);
            });
        } else {
            self.screen = Screen::IntegrationUnavailable;
        }
    }

    fn poll_frista_progress(&mut self) {
        let Some(rx) = &self.frista_rx else {
            return;
        };
        loop {
            match rx.try_recv() {
                Ok(FristaEvent::Progress(message)) => {
                    self.process_step = message;
                }
                Ok(FristaEvent::Done) => {
                    self.frista_rx = None;
                    self.screen = Screen::Success;
                    break;
                }
                Ok(FristaEvent::Failed(reason)) => {
                    self.frista_rx = None;
                    self.screen = Screen::IntegrationUnavailable;
                    self.status_message = Some(format!(
                        "Verifikasi wajah belum berhasil: {reason} Silakan minta bantuan petugas."
                    ));
                    break;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.frista_rx = None;
                    self.screen = Screen::IntegrationUnavailable;
                    self.status_message = Some(
                        "Proses Frista berhenti tiba-tiba. Silakan minta bantuan petugas."
                            .to_owned(),
                    );
                    break;
                }
            }
        }
    }

    fn return_to_welcome(&mut self) {
        self.patient_identifier.clear();
        self.validation_error = None;
        self.status_message = None;
        self.frista_rx = None;
        self.process_step.clear();
        self.coverage = None;
        self.flow = FlowKind::default();
        self.queue_number.clear();
        self.queue_checked = false;
        self.focus_input = false;
        self.screen = Screen::Welcome;
    }
}

impl eframe::App for ApmApp {
    fn update(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        static LIGHT_TITLE_BAR: std::sync::atomic::AtomicBool =
            std::sync::atomic::AtomicBool::new(false);
        if !LIGHT_TITLE_BAR.load(std::sync::atomic::Ordering::Relaxed)
            && frista::force_light_title_bar()
        {
            LIGHT_TITLE_BAR.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        self.poll_frista_progress();
        if matches!(self.screen, Screen::FristaProcess) {
            context.request_repaint_after(std::time::Duration::from_millis(200));
        } else if self.frista_embedded || self.maximized_by_embed {
            if self.frista_embedded {
                let _ = frista::unembed_and_hide_frista();
                self.frista_embedded = false;
            }
            if self.maximized_by_embed {
                context.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
                self.maximized_by_embed = false;
            }
        }
        egui::TopBottomPanel::bottom("apm-footer")
            .exact_height(72.0)
            .frame(
                egui::Frame::new()
                    .fill(BRAND_WHITE)
                    .stroke(egui::Stroke::new(1.0_f32, BRAND_BORDER))
                    .inner_margin(egui::Margin::symmetric(20, 8)),
            )
            .show(context, |ui| {
                ui.horizontal(|ui| {
                    if let Some(logo) = &self.brand_logo {
                        ui.image((logo.id(), egui::vec2(44.0, 44.0)));
                    }
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(
                                "YRSI KSWI Jabar — Software House",
                            )
                            .font(font_bold(14.0))
                            .color(BRAND_NAVY),
                        );
                        ui.label(
                            egui::RichText::new(
                                "Dikembangkan oleh Tim Pengembangan Teknologi Informasi  •  Hak Cipta © 2026  •  Penggunaan internal",
                            )
                            .size(12.0)
                            .color(BRAND_MUTED),
                        );
                    });
                });
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BRAND_BACKGROUND))
            .show(context, |ui| {
                if let Some(background) = &self.background_image {
                    paint_background_cover(ui.painter(), ui.max_rect(), background);
                }
                ui.vertical_centered(|ui| {
                    ui.add_space(20.0);
                    show_brand_header(ui);
                    ui.add_space(24.0);

                    match self.screen {
                        Screen::Welcome => self.show_welcome(ui),
                        Screen::Identify => self.show_identification(ui),
                        Screen::FristaProcess => self.show_frista_process(ui),
                        Screen::Success => self.show_success(ui),
                        Screen::CheckQueue => self.show_check_queue(ui),
                        Screen::IntegrationUnavailable => self.show_integration_status(ui),
                    }
                });
            });
    }
}

fn show_brand_header(ui: &mut egui::Ui) {
    let header_width = ui.available_width().min(560.0);
    ui.horizontal(|ui| {
        ui.add_space(((ui.available_width() - header_width) / 2.0).max(0.0));
        let (icon_rect, _) = ui.allocate_exact_size(egui::vec2(48.0, 48.0), egui::Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(icon_rect, 12.0, BRAND_EMERALD);
        painter.rect_filled(
            egui::Rect::from_center_size(icon_rect.center(), egui::vec2(24.0, 7.0)),
            2.0,
            BRAND_WHITE,
        );
        painter.rect_filled(
            egui::Rect::from_center_size(icon_rect.center(), egui::vec2(7.0, 24.0)),
            2.0,
            BRAND_WHITE,
        );
        ui.add_space(12.0);
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new("RSIA AL-ISLAM")
                    .font(font_bold(16.0))
                    .color(BRAND_EMERALD),
            );
            ui.heading("Anjungan Pendaftaran Mandiri");
            ui.label(
                egui::RichText::new("PROTOTIPE • PENDAFTARAN RAWAT JALAN")
                    .font(font_medium(13.0))
                    .color(BRAND_TEAL),
            );
        });
    });
}

impl ApmApp {
    /// Stepper pola "Title & Status": indikator lingkaran (nomor atau
    /// centang bila selesai) dengan judul langkah dan teks status di
    /// bawahnya, dihubungkan garis pemisah antar-langkah.
    fn show_stepper(&mut self, ui: &mut egui::Ui) {
        let Some((steps, current)) =
            stepper_state(self.flow, &self.screen, self.coverage, self.queue_checked)
        else {
            return;
        };
        let title_font = font_bold(20.0);
        let status_font = font_medium(16.0);
        let status_text = |index: usize| -> &'static str {
            if index < current {
                "Selesai"
            } else if index == current {
                "Berlangsung"
            } else {
                "Belum mulai"
            }
        };
        // Perkirakan lebar total untuk menengahkan rangkaian langkah.
        let column_widths: Vec<f32> = steps
            .iter()
            .enumerate()
            .map(|(index, label)| {
                let title_w = ui.fonts(|fonts| {
                    fonts
                        .layout_no_wrap((*label).to_owned(), title_font.clone(), BRAND_NAVY)
                        .size()
                        .x
                });
                let status_w = ui.fonts(|fonts| {
                    fonts
                        .layout_no_wrap(
                            status_text(index).to_owned(),
                            status_font.clone(),
                            BRAND_NAVY,
                        )
                        .size()
                        .x
                });
                title_w.max(status_w).max(44.0)
            })
            .collect();
        let separator_w = 56.0;
        let total: f32 = column_widths.iter().sum::<f32>()
            + separator_w * steps.len().saturating_sub(1) as f32
            + 8.0 * steps.len().saturating_sub(1) as f32;
        let leading = ((ui.available_width() - total) / 2.0).max(0.0);

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 4.0);
            ui.add_space(leading);
            for (index, label) in steps.iter().enumerate() {
                let done = index < current;
                let active = index == current;
                let title_color = if active || done {
                    BRAND_NAVY
                } else {
                    BRAND_MUTED
                };
                let status_color = if done {
                    BRAND_EMERALD
                } else if active {
                    BRAND_TEAL
                } else {
                    BRAND_MUTED
                };
                let column_w = column_widths[index];
                let (column, _response) =
                    ui.allocate_exact_size(egui::vec2(column_w, 100.0), egui::Sense::hover());
                let painter = ui.painter();
                paint_step_indicator(
                    painter,
                    egui::pos2(column.center().x, column.top() + 22.0),
                    done,
                    active,
                    index + 1,
                );
                painter.text(
                    egui::pos2(column.center().x, column.top() + 50.0),
                    egui::Align2::CENTER_TOP,
                    *label,
                    title_font.clone(),
                    title_color,
                );
                painter.text(
                    egui::pos2(column.center().x, column.top() + 76.0),
                    egui::Align2::CENTER_TOP,
                    status_text(index),
                    status_font.clone(),
                    status_color,
                );
                if index + 1 < steps.len() {
                    let (rect, _response) =
                        ui.allocate_exact_size(egui::vec2(separator_w, 44.0), egui::Sense::hover());
                    let y = rect.center().y;
                    let color = if done { BRAND_TEAL } else { BRAND_BORDER };
                    ui.painter().line_segment(
                        [egui::pos2(rect.min.x, y), egui::pos2(rect.max.x, y)],
                        egui::Stroke::new(3.0_f32, color),
                    );
                }
            }
        });
        ui.add_space(24.0);
    }

    fn show_welcome(&mut self, ui: &mut egui::Ui) {
        ui.label("Selamat datang. Pilih layanan Anda:");
        ui.add_space(20.0);

        let available_width = ui.available_width();
        let width = card_width(available_width);
        let row_padding = ((available_width - (width * 2.0 + 16.0)) / 2.0).max(0.0);
        let mut daftar_clicked = false;
        let mut checkin_umum_clicked = false;
        let mut checkin_bpjs_clicked = false;
        let mut cek_clicked = false;
        ui.horizontal(|ui| {
            ui.add_space(row_padding);
            daftar_clicked = menu_card(
                ui,
                width,
                "1. Daftar Hari Ini",
                "Khusus pasien umum\nDaftar kunjungan hari ini",
                CARD_GENERAL,
                BRAND_EMERALD,
            );
            ui.add_space(16.0);
            checkin_umum_clicked = menu_card(
                ui,
                width,
                "2. Check-in Pasien Umum",
                "Check-in kunjungan umum Anda",
                CARD_CHECKIN,
                BRAND_TEAL,
            );
        });
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            ui.add_space(row_padding);
            checkin_bpjs_clicked = menu_card(
                ui,
                width,
                "3. Check-in Pasien BPJS",
                "BPJS/JKN dengan verifikasi wajah",
                CARD_BPJS,
                BRAND_NAVY,
            );
            ui.add_space(16.0);
            cek_clicked = menu_card(
                ui,
                width,
                "4. Cek Nomor Urut Poliklinik",
                "Lihat nomor urut poli Anda",
                CARD_QUEUE,
                BRAND_GOLD,
            );
        });

        if daftar_clicked {
            self.choose_coverage(CoverageType::General, FlowKind::DaftarUmum);
        } else if checkin_umum_clicked {
            self.choose_coverage(CoverageType::General, FlowKind::CheckinGeneral);
        } else if checkin_bpjs_clicked {
            self.choose_coverage(CoverageType::Bpjs, FlowKind::CheckinBpjs);
        } else if cek_clicked {
            self.flow = FlowKind::CekNomorUrut;
            self.queue_number.clear();
            self.queue_checked = false;
            self.validation_error = None;
            self.focus_input = true;
            self.screen = Screen::CheckQueue;
        }
    }

    fn show_check_queue(&mut self, ui: &mut egui::Ui) {
        self.show_stepper(ui);
        ui.heading("Cek Nomor Urut Poli");
        ui.add_space(10.0);
        ui.label("Masukkan nomor urut poli / nomor rekam medis:");
        ui.add_space(12.0);
        let (input_changed, keypad_changed, submitted_by_scan) = ui
            .horizontal_top(|ui| {
                let row_width = 360.0 + 28.0 + 56.0 * 3.0 + 6.0 * 2.0;
                ui.add_space(((ui.available_width() - row_width) / 2.0).max(0.0));
                let queue_input = ui.add_sized(
                    [360.0, 48.0],
                    egui::TextEdit::singleline(&mut self.queue_number)
                        .vertical_align(egui::Align::Center)
                        .hint_text("Masukkan nomor urut poli Anda"),
                );
                if self.focus_input {
                    queue_input.request_focus();
                    self.focus_input = false;
                }
                let input_changed = queue_input.changed();
                let submitted_by_scan = queue_input.lost_focus()
                    && ui.input(|input| input.key_pressed(egui::Key::Enter));
                ui.add_space(28.0);
                let keypad_changed = numeric_keypad(ui, &mut self.queue_number);
                (input_changed, keypad_changed, submitted_by_scan)
            })
            .inner;
        if input_changed || keypad_changed {
            self.validation_error = None;
            self.queue_checked = false;
        }
        ui.add_space(16.0);
        ui.label(
            egui::RichText::new("Ketik atau pindai nomor, lalu pilih tombol di bawah.")
                .font(font_medium(16.0))
                .color(BRAND_MUTED),
        );

        if let Some(message) = &self.validation_error {
            ui.add_space(8.0);
            ui.colored_label(egui::Color32::RED, message);
        }
        if self.queue_checked {
            ui.add_space(10.0);
            ui.label(
                "Pencarian nomor urut belum terhubung ke SIMRS. Silakan tanya ke petugas untuk nomor urut Anda.",
            );
        }
        ui.add_space(24.0);
        let (back_clicked, cek_clicked) = navigation_buttons(
            ui,
            "Cek Nomor Urut  >",
            !self.queue_number.trim().is_empty(),
        );
        if back_clicked {
            self.return_to_welcome();
        }
        if submitted_by_scan || cek_clicked {
            self.check_queue();
        }
    }

    fn show_identification(&mut self, ui: &mut egui::Ui) {
        let Some(coverage) = self.coverage else {
            self.return_to_welcome();
            return;
        };

        self.show_stepper(ui);
        // Identitas ditampilkan apa adanya agar dapat diperiksa sebelum dikirim.
        let is_bpjs = coverage == CoverageType::Bpjs;
        let hint = if is_bpjs {
            "Masukkan No. Kartu BPJS / NIK di sini"
        } else {
            "Masukkan data uji saja"
        };
        let (input_changed, keypad_changed, scanner_submitted) = ui
            .horizontal_top(|ui| {
                let row_width = 440.0 + 28.0 + 56.0 * 3.0 + 6.0 * 2.0;
                ui.add_space(((ui.available_width() - row_width) / 2.0).max(0.0));
                let (input_changed, scanner_submitted) = ui
                    .vertical(|ui| {
                        ui.set_width(440.0);
                        ui.label(format!("Jalur: {}", coverage.label()));
                        ui.add_space(12.0);
                        ui.label(coverage.identifier_label());
                        ui.add_space(10.0);
                        let identifier_input = ui.add_sized(
                            [440.0, 48.0],
                            egui::TextEdit::singleline(&mut self.patient_identifier)
                                .vertical_align(egui::Align::Center)
                                .hint_text(hint),
                        );
                        if self.focus_input {
                            identifier_input.request_focus();
                            self.focus_input = false;
                        }
                        let input_changed = identifier_input.changed();
                        let scanner_submitted = identifier_input.lost_focus()
                            && ui.input(|input| input.key_pressed(egui::Key::Enter));
                        (input_changed, scanner_submitted)
                    })
                    .inner;
                ui.add_space(28.0);
                let keypad_changed = numeric_keypad(ui, &mut self.patient_identifier);
                (input_changed, keypad_changed, scanner_submitted)
            })
            .inner;
        if input_changed || keypad_changed {
            self.validation_error = None;
        }
        ui.add_space(16.0);
        ui.label(
            egui::RichText::new(if is_bpjs {
                "Pindai kartu BPJS atau ketik nomornya, lalu lanjutkan."
            } else {
                "Ketik atau pindai identitas Anda, lalu lanjutkan."
            })
            .font(font_medium(16.0))
            .color(BRAND_MUTED),
        );

        if let Some(message) = &self.validation_error {
            ui.add_space(8.0);
            ui.colored_label(egui::Color32::RED, message);
        }

        ui.add_space(24.0);
        let (back_clicked, submit_clicked) = navigation_buttons(
            ui,
            "Lanjutkan  >",
            !self.patient_identifier.trim().is_empty(),
        );
        if back_clicked {
            self.return_to_welcome();
        }

        if scanner_submitted || submit_clicked {
            self.submit_identifier();
        }
    }

    fn show_frista_process(&mut self, ui: &mut egui::Ui) {
        self.show_stepper(ui);
        egui::Frame::new()
            .fill(BRAND_WHITE)
            .stroke(egui::Stroke::new(1.0_f32, BRAND_BORDER))
            .corner_radius(14.0)
            .inner_margin(egui::Margin::symmetric(24, 16))
            .show(ui, |ui| {
                ui.set_max_width(1180.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new("Ikuti petunjuk Frista dan tetap menghadap kamera.")
                            .font(font_bold(20.0))
                            .color(BRAND_RED),
                    );
                    ui.add_space(8.0);
                    ui.spinner();
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(self.process_step.as_str())
                            .font(font_bold(22.0))
                            .color(BRAND_RED),
                    );
                });
            });
        ui.add_space(12.0);

        // Area embed Frista: lebar mengikuti ruang tersedia (maksimum
        // ukuran asli Frista), tinggi menjaga rasio 1180:540. Pada
        // layar sempit jendela APM dimaksimalkan agar Frista muat.
        let available = ui.available_width();
        if available < 1220.0 && !self.maximized_by_embed {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Maximized(true));
            self.maximized_by_embed = true;
        }
        let embed_w = (available - 8.0).clamp(320.0, 1180.0);
        let embed_h = embed_w * 540.0 / 1180.0;
        let (rect, _response) =
            ui.allocate_exact_size(egui::vec2(embed_w, embed_h), egui::Sense::hover());
        let pixels_per_point = ui.ctx().pixels_per_point();
        match frista::position_frista_over_apm_area(
            rect.min.x,
            rect.min.y,
            rect.max.x,
            rect.max.y,
            pixels_per_point,
        ) {
            Ok(()) => {
                self.frista_embedded = true;
            }
            Err(_) => {
                self.frista_embedded = false;
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "Menyiapkan Frista...",
                    font_bold(24.0),
                    BRAND_RED,
                );
            }
        }
    }

    fn show_success(&mut self, ui: &mut egui::Ui) {
        self.show_stepper(ui);
        ui.heading(
            egui::RichText::new("Selamat!")
                .font(font_bold(44.0))
                .color(BRAND_EMERALD),
        );
        ui.add_space(12.0);
        ui.label(
            egui::RichText::new("Anda berhasil terdaftar.")
                .font(font_bold(28.0)),
        );
        ui.add_space(10.0);
        ui.label("Verifikasi wajah berhasil. Terima kasih sudah menggunakan layanan pendaftaran mandiri.");
        ui.label("Silakan menemui petugas bila membutuhkan bantuan.");
        ui.add_space(20.0);

        if ui
            .add_sized([280.0, 52.0], egui::Button::new("Selesai"))
            .clicked()
        {
            self.return_to_welcome();
        }
    }

    fn show_integration_status(&mut self, ui: &mut egui::Ui) {
        self.show_stepper(ui);
        if let Some(message) = &self.status_message {
            ui.heading("Status Frista");
            ui.add_space(8.0);
            ui.label(message.as_str());
        } else {
            ui.heading("Integrasi belum dikonfigurasi");
            ui.add_space(8.0);
            ui.label(
                "Tidak ada data yang dikirim dan tidak ada pendaftaran atau nomor antrean yang dibuat.",
            );
            ui.label("Silakan minta bantuan petugas.");
        }
        ui.add_space(16.0);

        if ui.button("Kembali ke awal").clicked() {
            self.return_to_welcome();
        }
    }
}

fn validate_identifier(identifier: &str) -> Result<(), &'static str> {
    if identifier.trim().is_empty() {
        return Err("Data identitas wajib diisi.");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        ApmApp, CoverageType, FlowKind, Screen, card_width, stepper_state, validate_identifier,
    };

    #[test]
    fn rejects_empty_or_whitespace_identifier() {
        assert!(validate_identifier("").is_err());
        assert!(validate_identifier("   ").is_err());
    }

    #[test]
    fn accepts_non_empty_identifier_without_persisting_format_assumptions() {
        assert!(validate_identifier("TEST-ID-123").is_ok());
    }

    #[test]
    fn stepper_tracks_each_card_flow() {
        // Check-in BPJS: Check-in -> Verifikasi Wajah -> Selesai.
        assert_eq!(
            stepper_state(
                FlowKind::CheckinBpjs,
                &Screen::Identify,
                Some(CoverageType::Bpjs),
                false
            ),
            Some((&["Check-in", "Verifikasi Wajah", "Selesai"][..], 0))
        );
        assert_eq!(
            stepper_state(
                FlowKind::CheckinBpjs,
                &Screen::FristaProcess,
                Some(CoverageType::Bpjs),
                false
            )
            .map(|(steps, index)| (steps.len(), index)),
            Some((3, 1))
        );
        assert_eq!(
            stepper_state(
                FlowKind::CheckinBpjs,
                &Screen::Success,
                Some(CoverageType::Bpjs),
                false
            )
            .map(|(steps, index)| (steps.len(), index)),
            Some((3, 2))
        );
        // Daftar hari ini (umum) dan cek nomor urut punya stepper sendiri.
        assert_eq!(
            stepper_state(
                FlowKind::DaftarUmum,
                &Screen::Identify,
                Some(CoverageType::General),
                false
            )
            .map(|(steps, index)| (steps[0], index)),
            Some(("Isi Identitas", 0))
        );
        assert_eq!(
            stepper_state(FlowKind::CekNomorUrut, &Screen::CheckQueue, None, true)
                .map(|(steps, index)| (steps.len(), index)),
            Some((2, 1))
        );
        assert!(stepper_state(FlowKind::CheckinBpjs, &Screen::Welcome, None, false).is_none());
    }

    #[test]
    fn card_width_adapts_to_available_width() {
        assert_eq!(card_width(1200.0), 420.0);
        assert_eq!(card_width(900.0), 420.0);
        assert_eq!(card_width(600.0), 294.0);
    }

    #[test]
    fn two_menu_cards_fit_in_each_row_at_minimum_window_width() {
        let available_width = 680.0;
        let width = card_width(available_width);
        assert!(width * 2.0 + 12.0 <= available_width);
    }

    #[test]
    fn check_queue_requires_a_number() {
        let mut app = ApmApp {
            screen: Screen::CheckQueue,
            flow: FlowKind::CekNomorUrut,
            queue_number: String::new(),
            ..ApmApp::default()
        };
        app.check_queue();
        assert!(!app.queue_checked);
        assert!(app.validation_error.is_some());
        app.queue_number = "A-012".to_owned();
        app.check_queue();
        assert!(app.queue_checked);
        assert!(app.validation_error.is_none());
    }

    #[test]
    fn coverage_labels_match_the_registration_paths() {
        assert_eq!(CoverageType::General.label(), "Pasien umum");
        assert_eq!(CoverageType::Insurance.label(), "Asuransi");
        assert_eq!(CoverageType::Bpjs.label(), "BPJS / JKN");
    }

    fn bpjs_app(identifier: &str) -> ApmApp {
        ApmApp {
            brand_logo: None,
            background_image: None,
            screen: Screen::Identify,
            coverage: Some(CoverageType::Bpjs),
            patient_identifier: identifier.to_owned(),
            validation_error: None,
            status_message: None,
            frista_rx: None,
            process_step: String::new(),
            frista_embedded: false,
            flow: FlowKind::CheckinBpjs,
            queue_number: String::new(),
            queue_checked: false,
            maximized_by_embed: false,
            focus_input: false,
        }
    }

    fn drive_until_settled(app: &mut ApmApp) {
        for _ in 0..200 {
            app.poll_frista_progress();
            if !matches!(app.screen, Screen::FristaProcess) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("thread Frista tidak selesai tepat waktu");
    }

    #[test]
    fn bpjs_submission_enters_process_then_success_screen() {
        let mut app = bpjs_app("1234567890123");

        app.submit_identifier_with(|number, progress| {
            assert_eq!(number, "1234567890123");
            progress("Mengisi...");
            Ok(())
        });

        assert_eq!(app.patient_identifier, "");
        assert!(matches!(app.screen, Screen::FristaProcess));
        drive_until_settled(&mut app);
        assert!(matches!(app.screen, Screen::Success));
        assert!(app.status_message.is_none());
    }

    #[test]
    fn bpjs_submission_failure_is_reported_without_echoing_number() {
        let mut app = bpjs_app("1234567890123");

        app.submit_identifier_with(|_number, _progress| Err("Frista tidak ditemukan".to_owned()));
        drive_until_settled(&mut app);

        assert_eq!(app.patient_identifier, "");
        assert!(matches!(app.screen, Screen::IntegrationUnavailable));
        let status = app.status_message.expect("status kegagalan terisi");
        assert!(status.contains("Frista tidak ditemukan"));
        assert!(!status.contains("1234567890123"));
    }

    #[test]
    fn bpjs_submission_rejects_short_number_before_frista() {
        let mut app = bpjs_app("1234567890");

        app.submit_identifier_with(|_number, _progress| {
            panic!("pengisi Frista tidak boleh dipanggil untuk nomor pendek")
        });

        assert!(matches!(app.screen, Screen::Identify));
        let message = app.validation_error.expect("pesan validasi terisi");
        assert!(message.contains("minimal 13 digit"));
    }

    #[test]
    fn non_bpjs_submission_never_touches_frista() {
        let mut app = ApmApp {
            brand_logo: None,
            background_image: None,
            screen: Screen::Identify,
            coverage: Some(CoverageType::General),
            patient_identifier: "TEST-ID-123".to_owned(),
            validation_error: None,
            status_message: None,
            frista_rx: None,
            process_step: String::new(),
            frista_embedded: false,
            flow: FlowKind::DaftarUmum,
            queue_number: String::new(),
            queue_checked: false,
            maximized_by_embed: false,
            focus_input: false,
        };

        app.submit_identifier_with(|_number, _progress| {
            panic!("pengisi Frista tidak boleh dipanggil")
        });

        assert_eq!(app.patient_identifier, "");
        assert!(app.status_message.is_none());
        assert!(matches!(app.screen, Screen::IntegrationUnavailable));
    }
}
