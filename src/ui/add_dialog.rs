use std::path::Path;

use egui::{Align, Align2, Color32, Context, Id, Layout, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2};

use crate::app::{AddDialogState, DetectedGame, VeloxApp};
use crate::models::truncate_chars;
use crate::theme::*;
use crate::ui::widgets::*;

impl VeloxApp {
    pub fn show_add_dialog(&mut self, ctx: &Context) {
        let Some(mut dlg) = self.add_dialog.take() else { return; };
        let th = self.theme.clone();
        let ai_cfg = crate::ai::AiConfig {
            key: self.ai_key.clone(),
            model: self.ai_model.clone(),
            url: self.ai_url.clone(),
        };
        let mut close = false;
        let mut added: Vec<(String, String, Option<String>)> = Vec::new();

        let window_closed = modal_shell(
            ctx,
            "add-dialog",
            "AJOUTER DES JEUX",
            None,
            Vec2::new(620.0, 560.0),
            &th,
            |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                tab_bar(ui, &["Scanner des dossiers", "Manuel (.exe)", "IA (clé API)"], &mut dlg.tab, &th);
                ui.add_space(2.0);
                if dlg.tab == 0 {
                    scan_tab(ui, &mut dlg, &th, ctx, &mut added, &mut close);
                } else if dlg.tab == 1 {
                    manual_tab(ui, &mut dlg, &th, ctx, &mut added, &mut close);
                } else {
                    ai_tab(ui, &mut dlg, &th, ctx, &ai_cfg, &mut added, &mut close);
                }
            },
        );
        close = close || window_closed;

        let count = added.len();
        for (name, exe, cover) in added {
            // A random Roman emblem is assigned on add; it shows when there is no cover image.
            let emblem = crate::emblems::random_emblem();
            let _ = self.db.add_game(&name, &exe, cover.as_deref(), emblem);
        }
        if count > 0 {
            self.refresh_games();
            self.toast(
                format!(
                    "{} jeu{} ajouté{}.",
                    count,
                    if count > 1 { "x" } else { "" },
                    if count > 1 { "s" } else { "" }
                ),
                false,
            );
        }
        if !close {
            self.add_dialog = Some(dlg);
        }
    }
}

fn scan_tab(
    ui: &mut Ui,
    dlg: &mut AddDialogState,
    th: &Theme,
    ctx: &Context,
    added: &mut Vec<(String, String, Option<String>)>,
    close: &mut bool,
) {
    let avail = ui.available_width();

    // Header row
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("Dossiers à scanner").font(f_semi(15.0)).color(th.text));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if button(ui, 96.0, 30.0, "Tout effacer", Btn::Outline, th).clicked() {
                dlg.folders.clear();
                dlg.detected.clear();
                dlg.status.clear();
                dlg.status_error = false;
            }
            if button(ui, 152.0, 30.0, "+ Ajouter dossier", Btn::Primary, th).clicked() {
                if let Some(folder) = rfd::FileDialog::new()
                    .set_title("Sélectionner un dossier de jeux")
                    .pick_folder()
                {
                    let s = folder.to_string_lossy().to_string();
                    if !dlg.folders.contains(&s) {
                        dlg.folders.push(s);
                    }
                    let n = dlg.folders.len();
                    dlg.status = format!("{} dossier{} prêt{} à être analysé{}.", n, if n > 1 { "s" } else { "" }, if n > 1 { "s" } else { "" }, if n > 1 { "s" } else { "" });
                    dlg.status_error = false;
                    ctx.request_repaint();
                }
            }
        });
    });

    // Folder list
    let (list_rect, _) = ui.allocate_exact_size(Vec2::new(avail, 66.0), Sense::hover());
    {
        let painter = ui.painter();
        glass_panel(painter, list_rect, 12, th.input_bg, th.border, Some(th.highlight), None);
    }
    if dlg.folders.is_empty() {
        ui.painter().text(
            list_rect.center(),
            Align2::CENTER_CENTER,
            "Aucun dossier sélectionné.",
            f_reg(14.0),
            th.text_dim,
        );
    } else {
        let mut remove_idx: Option<usize> = None;
        let mut list_ui = ui.new_child(UiBuilder::new().max_rect(list_rect.shrink2(Vec2::new(8.0, 4.0))));
        egui::ScrollArea::vertical()
            .id_salt("folders-list")
            .auto_shrink([false, false])
            .show(&mut list_ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                for (i, folder) in dlg.folders.iter().enumerate() {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
                    let is_dir = Path::new(folder).is_dir();
                    ui.painter().text(
                        Pos2::new(r.left() + 4.0, r.center().y),
                        Align2::LEFT_CENTER,
                        truncate_chars(folder, 66),
                        f_reg(14.0),
                        if is_dir { th.text } else { th.danger },
                    );
                    let mut rm_ui = ui.new_child(
                        UiBuilder::new().max_rect(Rect::from_min_size(
                            Pos2::new(r.right() - 24.0, r.center().y - 11.0),
                            Vec2::splat(22.0),
                        )),
                    );
                    if icon_button(&mut rm_ui, 22.0, Icon::Close, th, "Retirer ce dossier", false).clicked() {
                        remove_idx = Some(i);
                    }
                }
            });
        if let Some(i) = remove_idx {
            dlg.folders.remove(i);
        }
    }

    // Scan button
    if button(ui, avail, 36.0, "Scanner les dossiers", Btn::Outline, th).clicked() {
        dlg.detected.clear();
        if dlg.folders.is_empty() {
            dlg.status = "Aucun dossier sélectionné.".to_string();
            dlg.status_error = true;
        } else {
            let mut found = 0usize;
            let mut missing: Vec<String> = Vec::new();
            for f in &dlg.folders {
                let folder = Path::new(f);
                match crate::scan::find_best_exe(folder) {
                    Some(exe) => {
                        dlg.detected.push(DetectedGame {
                            name: crate::scan::pretty_name(folder),
                            exe_path: exe.to_string_lossy().to_string(),
                            selected: true,
                        });
                        found += 1;
                    }
                    None => missing.push(
                        folder
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| f.clone()),
                    ),
                }
            }
            if missing.is_empty() {
                dlg.status = format!(
                    "{} jeu{} détecté{} sur {} dossier{}.",
                    found,
                    if found > 1 { "x" } else { "" },
                    if found > 1 { "s" } else { "" },
                    dlg.folders.len(),
                    if dlg.folders.len() > 1 { "s" } else { "" }
                );
            } else {
                dlg.status = format!("{} trouvé(s). Aucun .exe dans : {}", found, missing.join(", "));
            }
            dlg.status_error = found == 0;
        }
    }

    // Status
    let status_col = if dlg.status_error { th.danger } else { th.text_dim };
    ui.label(egui::RichText::new(truncate_chars(&dlg.status, 82)).font(f_reg(13.5)).color(status_col));

    // Detected list
    let (det_rect, _) = ui.allocate_exact_size(Vec2::new(avail, 148.0), Sense::hover());
    {
        let painter = ui.painter();
        glass_panel(painter, det_rect, 12, th.bg, th.border, Some(th.highlight), None);
    }
    if dlg.detected.is_empty() {
        ui.painter().text(
            det_rect.center(),
            Align2::CENTER_CENTER,
            "Les jeux détectés apparaîtront ici.",
            f_reg(14.0),
            th.text_dim,
        );
    } else {
        let mut remove_det: Option<usize> = None;
        let mut det_ui = ui.new_child(UiBuilder::new().max_rect(det_rect.shrink(6.0)));
        egui::ScrollArea::vertical()
            .id_salt("detected-list")
            .auto_shrink([false, false])
            .show(&mut det_ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                for (idx, det) in dlg.detected.iter_mut().enumerate() {
                    let (row_rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 52.0), Sense::hover());
                    {
                        let painter = ui.painter();
                        glass_panel(painter, row_rect, 10, th.surface_strong, th.border, None, None);
                    }
                    // checkbox
                    let cb_rect = Rect::from_min_size(
                        Pos2::new(row_rect.left() + 10.0, row_rect.center().y - 10.0),
                        Vec2::splat(20.0),
                    );
                    let mut cb_ui = ui.new_child(UiBuilder::new().max_rect(cb_rect));
                    checkbox(&mut cb_ui, &mut det.selected, th);

                    // name input
                    let input_x = row_rect.left() + 40.0;
                    let input_w = row_rect.width() - 40.0 - 40.0;
                    let in_rect = Rect::from_min_size(Pos2::new(input_x, row_rect.top() + 4.0), Vec2::new(input_w, 28.0));
                    let mut in_ui = ui.new_child(UiBuilder::new().max_rect(in_rect).layout(Layout::top_down(Align::LEFT)));
                    in_ui.spacing_mut().item_spacing.y = 0.0;
                    // compact text edit
                    let frame = egui::Frame::new()
                        .fill(th.input_bg)
                        .stroke(Stroke::new(1.0, th.border_hl))
                        .corner_radius(cr(8))
                        .inner_margin(egui::Margin::symmetric(9, 4));
                    frame.show(&mut in_ui, |ui| {
                        ui.add_sized(
                            [input_w - 18.0, 20.0],
                            egui::TextEdit::singleline(&mut det.name)
                                .id(Id::new(("detected-name", idx)))
                                .frame(false)
                                .hint_text(egui::RichText::new("Nom du jeu").color(th.text_dim).font(f_reg(14.0)))
                                .text_color(th.text)
                                .font(f_semi(14.5)),
                        );
                    });
                    ui.painter().text(
                        Pos2::new(input_x + 2.0, row_rect.bottom() - 10.0),
                        Align2::LEFT_CENTER,
                        truncate_chars(&det.exe_path, 70),
                        f_reg(11.5),
                        th.text_dim,
                    );

                    // remove
                    let rm_rect = Rect::from_min_size(
                        Pos2::new(row_rect.right() - 32.0, row_rect.center().y - 12.0),
                        Vec2::splat(24.0),
                    );
                    let mut rm_ui = ui.new_child(UiBuilder::new().max_rect(rm_rect));
                    if icon_button(&mut rm_ui, 24.0, Icon::Close, th, "Retirer", false).clicked() {
                        remove_det = Some(idx);
                    }
                }
            });
        if let Some(i) = remove_det {
            dlg.detected.remove(i);
        }
    }

    // Bottom actions
    ui.horizontal(|ui| {
        if button(ui, 130.0, 34.0, "Tout sélectionner", Btn::Outline, th).clicked() {
            for d in &mut dlg.detected {
                d.selected = true;
            }
        }
        if button(ui, 98.0, 34.0, "Tout désel.", Btn::Outline, th).clicked() {
            for d in &mut dlg.detected {
                d.selected = false;
            }
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if button(ui, 164.0, 34.0, "Ajouter la sélection", Btn::Primary, th).clicked() {
                let picked: Vec<(String, String)> = dlg
                    .detected
                    .iter()
                    .filter(|d| d.selected && !d.name.trim().is_empty())
                    .map(|d| (d.name.trim().to_string(), d.exe_path.clone()))
                    .collect();
                if picked.is_empty() {
                    dlg.status = "Sélectionnez au moins un jeu.".to_string();
                    dlg.status_error = true;
                } else {
                    for (name, exe) in picked {
                        added.push((name, exe, None));
                    }
                    *close = true;
                }
            }
        });
    });
}

fn manual_tab(
    ui: &mut Ui,
    dlg: &mut AddDialogState,
    th: &Theme,
    ctx: &Context,
    added: &mut Vec<(String, String, Option<String>)>,
    close: &mut bool,
) {
    ui.spacing_mut().item_spacing.y = 5.0;
    let w = ui.available_width();

    section_title(ui, "Nom du jeu", th);
    let name_err = !dlg.manual_error.is_empty() && dlg.manual_name.trim().is_empty();
    text_input(
        ui,
        Id::new("add-manual-name"),
        &mut dlg.manual_name,
        "Entrez le nom du jeu…",
        th,
        w,
        name_err,
    );

    ui.add_space(6.0);
    section_title(ui, "Exécutable (.exe, .lnk)", th);
    ui.horizontal(|ui| {
        let bw = 114.0;
        let iw = (ui.available_width() - bw - 8.0).max(100.0);
        let exe_err = !dlg.manual_error.is_empty() && dlg.manual_exe.trim().is_empty();
        text_input(
            ui,
            Id::new("add-manual-exe"),
            &mut dlg.manual_exe,
            "Sélectionnez l'exécutable du jeu…",
            th,
            iw,
            exe_err,
        );
        if button(ui, bw, 36.0, "Parcourir…", Btn::Outline, th).clicked() {
            if let Some(path) = rfd::FileDialog::new()
                .set_title("Sélectionner l'exécutable du jeu")
                .add_filter("Exécutables", &["exe", "lnk", "bat", "cmd"])
                .pick_file()
            {
                if dlg.manual_name.trim().is_empty() {
                    if let Some(parent) = path.parent() {
                        dlg.manual_name = crate::scan::pretty_name(parent);
                    }
                }
                dlg.manual_exe = path.to_string_lossy().to_string();
                ctx.request_repaint();
            }
        }
    });

    ui.add_space(6.0);
    section_title(ui, "Photo de couverture (optionnel, format 1:1)", th);
    ui.label(
        egui::RichText::new("Sans photo, une icône romaine aléatoire sera attribuée au jeu.")
            .font(f_reg(12.5))
            .color(th.text_dim),
    );
    ui.horizontal(|ui| {
        let bw = 114.0;
        let iw = (ui.available_width() - bw - 8.0).max(100.0);
        text_input(
            ui,
            Id::new("add-manual-cover"),
            &mut dlg.manual_cover,
            "PNG, JPG, WEBP, BMP…",
            th,
            iw,
            false,
        );
        if button(ui, bw, 36.0, "Parcourir…", Btn::Outline, th).clicked() {
            if let Some(path) = rfd::FileDialog::new()
                .set_title("Sélectionner une image de couverture")
                .add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp"])
                .pick_file()
            {
                dlg.manual_cover = path.to_string_lossy().to_string();
                ctx.request_repaint();
            }
        }
    });

    if !dlg.manual_error.is_empty() {
        ui.add_space(4.0);
        ui.label(egui::RichText::new(&dlg.manual_error).font(f_semi(14.0)).color(th.danger));
    }

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if button(ui, 100.0, 38.0, "Annuler", Btn::Outline, th).clicked() {
            *close = true;
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if button(ui, 140.0, 38.0, "Ajouter", Btn::Primary, th).clicked() {
                let name = dlg.manual_name.trim().to_string();
                let exe = dlg.manual_exe.trim().trim_matches('"').to_string();
                if name.is_empty() {
                    dlg.manual_error = "Le nom du jeu est obligatoire.".to_string();
                } else if exe.is_empty() {
                    dlg.manual_error = "Sélectionnez l'exécutable du jeu.".to_string();
                } else if !Path::new(&exe).exists() {
                    dlg.manual_error = format!("Fichier introuvable : {}", exe);
                } else {
                    let cover = {
                        let c = dlg.manual_cover.trim().to_string();
                        if c.is_empty() { None } else { Some(c) }
                    };
                    added.push((name, exe, cover));
                    *close = true;
                }
            }
        });
    });

    let _ = Color32::TRANSPARENT;
}

fn ai_tab(
    ui: &mut Ui,
    dlg: &mut AddDialogState,
    th: &Theme,
    ctx: &Context,
    cfg: &crate::ai::AiConfig,
    added: &mut Vec<(String, String, Option<String>)>,
    close: &mut bool,
) {
    ui.spacing_mut().item_spacing.y = 6.0;
    let w = ui.available_width();

    // Poll the background request.
    if dlg.ai_rx.is_some() {
        let msg = dlg.ai_rx.as_ref().and_then(|rx| rx.try_recv().ok());
        match msg {
            Some(res) => {
                dlg.ai_rx = None;
                dlg.ai_pending = false;
                match res {
                    Ok((exe, name)) => {
                        dlg.ai_status = format!("Lanceur trouvé : {}", exe);
                        dlg.ai_error = false;
                        dlg.ai_result = Some((name, exe));
                    }
                    Err(e) => {
                        dlg.ai_status = e;
                        dlg.ai_error = true;
                        dlg.ai_result = None;
                    }
                }
            }
            None => {
                ctx.request_repaint_after(std::time::Duration::from_millis(200));
            }
        }
    }

    section_title(ui, "Dossier du jeu à analyser", th);
    ui.horizontal(|ui| {
        let bw = 114.0;
        let iw = (ui.available_width() - bw - 8.0).max(100.0);
        text_input(
            ui,
            Id::new("add-ai-folder"),
            &mut dlg.ai_folder,
            "Sélectionnez le dossier du jeu…",
            th,
            iw,
            false,
        );
        if button(ui, bw, 36.0, "Parcourir…", Btn::Outline, th).clicked() {
            if let Some(folder) = rfd::FileDialog::new()
                .set_title("Sélectionner le dossier du jeu")
                .pick_folder()
            {
                dlg.ai_folder = folder.to_string_lossy().to_string();
                dlg.ai_result = None;
                dlg.ai_status.clear();
                ctx.request_repaint();
            }
        }
    });

    if cfg.key.trim().is_empty() {
        ui.label(
            egui::RichText::new("Aucune clé API configurée. Ouvrez Paramètres pour ajouter votre clé, le modèle et l'URL de l'API.")
                .font(f_semi(13.5))
                .color(th.danger),
        );
    } else {
        ui.label(
            egui::RichText::new(format!("L'IA analyse les exécutables du dossier et choisit le vrai lanceur du jeu. Modèle : {}", cfg.model))
                .font(f_reg(13.0))
                .color(th.text_dim),
        );
    }

    ui.add_space(2.0);
    let can_ask = !dlg.ai_pending && !dlg.ai_folder.trim().is_empty() && !cfg.key.trim().is_empty();
    let resp = button(
        ui,
        w,
        38.0,
        if dlg.ai_pending { "Recherche en cours…" } else { "Demander à l'IA de trouver le lanceur" },
        if can_ask { Btn::Primary } else { Btn::Outline },
        th,
    );
    if resp.clicked() && can_ask {
        let folder_str = dlg.ai_folder.trim().trim_matches('"').to_string();
        let folder = Path::new(&folder_str).to_path_buf();
        if !folder.is_dir() {
            dlg.ai_status = "Dossier introuvable.".to_string();
            dlg.ai_error = true;
            dlg.ai_result = None;
        } else {
            let folder_name = folder
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| folder_str.clone());
            let cfg_owned = cfg.clone();
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let res = crate::ai::find_launcher(&cfg_owned, &folder, &folder_name);
                let _ = tx.send(res);
            });
            dlg.ai_rx = Some(rx);
            dlg.ai_pending = true;
            dlg.ai_result = None;
            dlg.ai_status = "L'IA cherche le lanceur…".to_string();
            dlg.ai_error = false;
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
    }

    if !dlg.ai_status.is_empty() {
        let col = if dlg.ai_error { th.danger } else { th.text_dim };
        ui.label(egui::RichText::new(truncate_chars(&dlg.ai_status, 96)).font(f_reg(13.5)).color(col));
    }

    // Result card
    let (card, _) = ui.allocate_exact_size(Vec2::new(w, 152.0), Sense::hover());
    {
        let p = ui.painter();
        glass_panel(p, card, 12, th.bg, th.border, Some(th.highlight), None);
    }
    if let Some((name, exe)) = dlg.ai_result.clone() {
        let p = ui.painter().clone();
        p.text(
            Pos2::new(card.left() + 14.0, card.top() + 14.0),
            Align2::LEFT_TOP,
            "LANCEUR PROPOSÉ PAR L'IA",
            f_semi(11.5),
            th.accent,
        );
        p.text(
            Pos2::new(card.left() + 14.0, card.top() + 36.0),
            Align2::LEFT_TOP,
            truncate_chars(&name, 46),
            f_bold(19.0),
            th.text,
        );
        p.text(
            Pos2::new(card.left() + 14.0, card.top() + 66.0),
            Align2::LEFT_TOP,
            truncate_chars(&exe, 78),
            f_reg(13.0),
            th.text_dim,
        );
        let btn_rect = Rect::from_min_size(
            Pos2::new(card.left() + 14.0, card.bottom() - 46.0),
            Vec2::new(170.0, 34.0),
        );
        let mut b_ui = ui.new_child(UiBuilder::new().max_rect(btn_rect).layout(Layout::left_to_right(Align::Center)));
        if button(&mut b_ui, 170.0, 34.0, "Ajouter ce jeu", Btn::Primary, th).clicked() {
            added.push((name.clone(), exe.clone(), None));
            *close = true;
        }
        let next_rect = Rect::from_min_size(
            Pos2::new(card.left() + 196.0, card.bottom() - 46.0),
            Vec2::new(140.0, 34.0),
        );
        let mut n_ui = ui.new_child(UiBuilder::new().max_rect(next_rect).layout(Layout::left_to_right(Align::Center)));
        if button(&mut n_ui, 140.0, 34.0, "Effacer", Btn::Outline, th).clicked() {
            dlg.ai_result = None;
            dlg.ai_status.clear();
        }
    } else {
        let msg = if dlg.ai_pending {
            "Patientez, la réponse arrive…"
        } else {
            "Le lanceur trouvé par l'IA s'affichera ici."
        };
        ui.painter().text(
            card.center(),
            Align2::CENTER_CENTER,
            msg,
            f_reg(14.0),
            th.text_dim,
        );
    }
}
