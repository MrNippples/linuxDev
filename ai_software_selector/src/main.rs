use eframe::{egui, epi};
use std::sync::mpsc::{self, Receiver};
use std::thread;

fn main() {
    let app = AiSelectorApp::default();
    let native_options = eframe::NativeOptions::default();
    eframe::run_native("AI Software Selector", native_options, Box::new(|_cc| Box::new(app)));
}

#[derive(Clone, serde::Deserialize, serde::Serialize, Debug)]
struct Software {
    name: String,
    description: String,
    launch_command: Option<String>,
}

enum View {
    Search,
    Selection,
    Manage,
    Settings,
    Theme,
}

struct AiSelectorApp {
    // current persisted list (can be replaced by AI suggestions)
    softwares: Vec<Software>,
    selected: Vec<bool>,
    // search UI
    query: String,
    // manage form inputs
    new_name: String,
    new_description: String,
    new_launch: String,
    // AI settings
    model: String,
    endpoint: String,
    max_tokens: usize,
    temperature: f32,
    // theme settings
    theme_dark: bool,
    accent: egui::Color32,
    font_size: f32,
    // manage edit/delete state
    edit_index: Option<usize>,
    pending_delete: Option<usize>,
    // ai results
    ai_output: String,
    is_loading: bool,
    rx: Option<Receiver<String>>,
    view: View,
}

impl Default for AiSelectorApp {
    fn default() -> Self {
        let softwares = vec![
            Software { name: "VS Code".into(), description: "Editor - many AI extensions".into(), launch_command: None },
            Software { name: "Jupyter".into(), description: "Notebooks - AI-assisted analysis".into(), launch_command: None },
            Software { name: "Figma".into(), description: "Design tool - AI plugins".into(), launch_command: None },
            Software { name: "Photoshop".into(), description: "Image editor - generative tools".into(), launch_command: None },
            Software { name: "Slack".into(), description: "Messaging - AI assistants".into(), launch_command: None },
        ];
        let selected = vec![false; softwares.len()];
        Self { softwares, selected, query: String::new(), new_name: String::new(), new_description: String::new(), new_launch: String::new(), model: "gpt-4o-mini".into(), endpoint: "https://api.openai.com/v1/chat/completions".into(), max_tokens: 800, temperature: 0.2, theme_dark: false, accent: egui::Color32::from_rgb(60,120,180), font_size: 22.0, edit_index: None, pending_delete: None, ai_output: String::new(), is_loading: false, rx: None, view: View::Search }
    }
}

impl epi::App for AiSelectorApp {
    fn name(&self) -> &str { "AI Software Selector" }

    fn update(&mut self, ctx: &egui::CtxRef, _frame: &epi::Frame) {
        if let Some(rx) = &self.rx {
            if let Ok(msg) = rx.try_recv() {
                self.is_loading = false;
                // try parse JSON array of softwares
                match serde_json::from_str::<Vec<Software>>(&msg) {
                    Ok(list) => {
                        self.softwares = list;
                        self.selected = vec![false; self.softwares.len()];
                        self.ai_output = "Parsed AI suggestions successfully.".into();
                        // switch to selection page to let user act
                        self.view = View::Selection;
                    }
                    Err(_) => {
                        // not JSON - show raw output - maybe working but missing fields, or parse error with details
                        self.ai_output = msg;
                        self.view = View::Selection;
                    }
                }
                self.rx = None;
            }
        }

        // Apply selected visual theme and spacing - and other styling based on settings
        if self.theme_dark { ctx.set_visuals(egui::Visuals::dark()); } else { ctx.set_visuals(egui::Visuals::light()); }
        ctx.style_mut().spacing.item_spacing = egui::vec2(8.0, 8.0);
        ctx.style_mut().text_styles.insert(egui::TextStyle::Heading, egui::FontId::proportional(self.font_size));

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("AI Medical Software Helper");
                ui.with_layout(egui::Layout::right_to_left(), |ui| {
                    if ui.small_button("Theme").clicked() { self.view = View::Theme; }
                    if ui.small_button("Settings").clicked() { self.view = View::Settings; }
                    if ui.small_button("Manage Apps").clicked() { self.view = View::Manage; }
                    if ui.small_button("Selection").clicked() { self.view = View::Selection; }
                    if ui.small_button("Search").clicked() { self.view = View::Search; }
                });
            });

            match &self.view {
                View::Search => {
                    ui.label("Describe the medical problem you need software for:");
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut self.query).hint_text("e.g. diabetic foot ulcer tracking"));
                        if ui.add_enabled(!self.is_loading, egui::Button::new("Analyze")).clicked() {
                            let prompt = format!(
                                "Provide a JSON array of recommended medical software for this problem. Each item must have 'name', 'description', and optional 'launch_command' (command to run the app on Windows). Problem: {}\nReturn ONLY valid JSON.",
                                self.query
                            );
                            self.is_loading = true;
                            self.ai_output.clear();
                            let (tx, rx) = mpsc::channel();
                            self.rx = Some(rx);
                            let p = prompt.clone();
                            let model = self.model.clone();
                            let endpoint = self.endpoint.clone();
                            let max_tokens = self.max_tokens;
                            let temperature = self.temperature;
                            thread::spawn(move || {
                                let res = ai_request(&p, &model, max_tokens, temperature, &endpoint);
                                let _ = tx.send(res);
                            });
                        }

                        if ui.button("App Selection").clicked() {
                            self.view = View::Selection;
                        }
                    });

                    ui.separator();
                    if self.is_loading {
                        ui.label("Analyzing... (uses your OPENAI_API_KEY environment variable)");
                    }
                    ui.label("AI Output (raw or parse errors):");
                    ui.add(egui::TextEdit::multiline(&mut self.ai_output).desired_rows(6));
                }

                View::Selection => {
                    ui.label("Application Selection:");
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        for (i, s) in self.softwares.iter().enumerate() {
                            ui.add_space(6.0);
                            ui.group(|ui| {
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(egui::RichText::new(&s.name).heading());
                                        ui.colored_label(self.accent, &s.description);
                                    });
                                    ui.with_layout(egui::Layout::right_to_left(), |ui| {
                                        if ui.add_sized([80.0, 30.0], egui::Button::new("Launch")).clicked() {
                                            if let Some(cmd) = &s.launch_command {
                                                let _ = try_launch(cmd);
                                            } else {
                                                let _ = try_launch(&s.name);
                                            }
                                        }
                                    });
                                });
                            });
                        }
                    });

                    ui.horizontal(|ui| {
                        if ui.button("Back to Search").clicked() { self.view = View::Search; }
                        if ui.add_enabled(!self.is_loading, egui::Button::new("Analyze Selected with AI")).clicked() {
                            let choices: Vec<String> = self.softwares.iter().zip(self.selected.iter())
                                .filter_map(|(s, sel)| if *sel { Some(s.name.clone()) } else { None })
                                .collect();
                            let prompt = format!("Suggest AI integration ideas and feasibility for these products:\n{}", choices.join(", "));
                            self.is_loading = true;
                            self.ai_output = "".into();
                            let (tx, rx) = mpsc::channel();
                            self.rx = Some(rx);
                            let p = prompt.clone();
                            let model = self.model.clone();
                            let endpoint = self.endpoint.clone();
                            let max_tokens = self.max_tokens;
                            let temperature = self.temperature;
                            thread::spawn(move || {
                                let res = ai_request(&p, &model, max_tokens, temperature, &endpoint);
                                let _ = tx.send(res);
                            });
                        }
                    });

                    ui.separator();
                    ui.label("AI Response:");
                    ui.add(egui::TextEdit::multiline(&mut self.ai_output).desired_rows(8));
                }
                View::Manage => {
                    ui.label("Add a new software to the selection list:");
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.label("Name:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_name));
                        ui.label("Description:");
                        ui.add(egui::TextEdit::multiline(&mut self.new_description).desired_rows(3));
                        ui.label("Optional launch command (Windows use full path or start command):");
                        ui.add(egui::TextEdit::singleline(&mut self.new_launch));
                        ui.add_space(6.0);
                        let adding = self.edit_index.is_none();
                        if adding {
                            if ui.add_enabled(!self.new_name.is_empty(), egui::Button::new("Add Software")).clicked() {
                                let s = Software { name: self.new_name.trim().to_string(), description: self.new_description.trim().to_string(), launch_command: if self.new_launch.trim().is_empty() { None } else { Some(self.new_launch.trim().to_string()) } };
                                self.softwares.push(s);
                                self.selected.push(false);
                                self.new_name.clear(); self.new_description.clear(); self.new_launch.clear();
                                self.ai_output = "Software added.".into();
                            }
                        } else if let Some(idx) = self.edit_index {
                            ui.horizontal(|ui| {
                                if ui.add_enabled(!self.new_name.is_empty(), egui::Button::new("Save Changes")).clicked() {
                                    if let Some(s) = self.softwares.get_mut(idx) {
                                        s.name = self.new_name.trim().to_string();
                                        s.description = self.new_description.trim().to_string();
                                        s.launch_command = if self.new_launch.trim().is_empty() { None } else { Some(self.new_launch.trim().to_string()) };
                                    }
                                    self.edit_index = None;
                                    self.new_name.clear(); self.new_description.clear(); self.new_launch.clear();
                                    self.ai_output = "Changes saved.".into();
                                }
                                if ui.button("Cancel Edit").clicked() {
                                    self.edit_index = None;
                                    self.new_name.clear(); self.new_description.clear(); self.new_launch.clear();
                                }
                            });
                        }
                    });
                    ui.add_space(8.0);
                    ui.separator();
                    ui.label("Current managed apps:");

                    // Confirm delete area
                    if let Some(del_idx) = self.pending_delete {
                        if let Some(s) = self.softwares.get(del_idx) {
                            ui.add_space(6.0);
                            ui.group(|ui| {
                                ui.colored_label(egui::Color32::from_rgb(200,40,40), format!("Delete '{}' ?", s.name));
                                ui.horizontal(|ui| {
                                    if ui.button("Confirm Delete").clicked() {
                                        // remove item, adjust selected and edit_index
                                        self.softwares.remove(del_idx);
                                        self.selected.remove(del_idx);
                                        if let Some(ei) = self.edit_index {
                                            if ei == del_idx { self.edit_index = None; self.new_name.clear(); self.new_description.clear(); self.new_launch.clear(); }
                                            else if ei > del_idx { self.edit_index = Some(ei - 1); }
                                        }
                                        self.pending_delete = None;
                                        self.ai_output = "Software deleted.".into();
                                    }
                                    if ui.button("Cancel").clicked() {
                                        self.pending_delete = None;
                                    }
                                });
                            });
                        }
                    }

                    egui::ScrollArea::vertical().show(ui, |ui| {
                        for (i, s) in self.softwares.iter().enumerate() {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(egui::RichText::new(&s.name).strong());
                                    ui.small_label(&s.description);
                                });
                                ui.with_layout(egui::Layout::right_to_left(), |ui| {
                                    if ui.button("Delete").clicked() {
                                        self.pending_delete = Some(i);
                                    }
                                    if ui.button("Edit").clicked() {
                                        self.edit_index = Some(i);
                                        self.new_name = s.name.clone();
                                        self.new_description = s.description.clone();
                                        self.new_launch = s.launch_command.clone().unwrap_or_default();
                                    }
                                });
                            });
                            ui.separator();
                        }
                    });
                }
                View::Settings => {
                    ui.label("AI Settings:");
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label("Model:");
                        ui.add(egui::TextEdit::singleline(&mut self.model));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Endpoint:");
                        ui.add(egui::TextEdit::singleline(&mut self.endpoint));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Max tokens:");
                        ui.add(egui::DragValue::new(&mut self.max_tokens).clamp_range(64..=2048));
                        ui.label("Temperature:");
                        ui.add(egui::Slider::new(&mut self.temperature, 0.0..=1.0));
                    });
                    ui.add_space(6.0);
                    if ui.button("Save Settings").clicked() {
                        self.ai_output = "AI settings saved.".into();
                    }
                }
                View::Theme => {
                    ui.label("Theme customization:");
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label("Dark mode:");
                        ui.checkbox(&mut self.theme_dark, "");
                    });
                    ui.horizontal(|ui| {
                        ui.label("Accent color:");
                        ui.color_edit_button_rgb(&mut self.accent);
                    });
                    ui.horizontal(|ui| {
                        ui.label("Heading size:");
                        ui.add(egui::Slider::new(&mut self.font_size, 14.0..=32.0));
                    });
                    ui.add_space(6.0);
                    if ui.button("Apply Theme").clicked() {
                        self.ai_output = "Theme applied.".into();
                    }
                }
                }
            }
        });
    }
}

fn try_launch(cmd: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        // use cmd /C start "" "<cmd>"
        let status = std::process::Command::new("cmd")
            .args(&["/C", "start", "", cmd])
            .status()
            .map_err(|e| format!("failed to spawn: {}", e))?;
        if status.success() { Ok(()) } else { Err(format!("exit: {}", status)) }
    }
    #[cfg(not(target_os = "windows"))]
    {
        // try to run the command directly
        let parts: Vec<&str> = cmd.split_whitespace().collect();
        if parts.is_empty() { return Err("empty command".into()); }
        let mut c = std::process::Command::new(parts[0]);
        if parts.len() > 1 { c.args(&parts[1..]); }
        let status = c.status().map_err(|e| format!("failed to spawn: {}", e))?;
        if status.success() { Ok(()) } else { Err(format!("exit: {}", status)) }
    }
}

fn ai_request(prompt: &str, model: &str, max_tokens: usize, temperature: f32, endpoint: &str) -> String {
    use reqwest::blocking::Client;
    use serde_json::{json, Value};
    let key = std::env::var("OPENAI_API_KEY").unwrap_or_default();
    if key.is_empty() {
        // Demo mode: return mock medical software suggestions when no API key is set
        let demo_response = r#"[
            {"name": "EMR Pro", "description": "Electronic Medical Records system with AI-assisted diagnosis", "launch_command": null},
            {"name": "MedImage Analyzer", "description": "Medical imaging analysis with AI predictions", "launch_command": null},
            {"name": "Patient Portal", "description": "HIPAA-compliant patient communication platform", "launch_command": null},
            {"name": "LabHub", "description": "Laboratory information system with data analytics", "launch_command": null},
            {"name": "Schedule Master", "description": "Appointment scheduling with AI-optimized slots", "launch_command": null}
        ]"#;
        return demo_response.to_string();
    }

    let client = Client::new();
    let url = endpoint;
    let payload = json!({
        "model": model,
        "messages": [{"role":"user","content": prompt}],
        "max_tokens": max_tokens,
        "temperature": temperature
    });

    match client.post(url)
        .bearer_auth(key)
        .json(&payload)
        .send() {
            Ok(resp) => match resp.json::<Value>() {
                Ok(v) => {
                    if let Some(content) = v.get("choices")
                        .and_then(|c| c.get(0))
                        .and_then(|c0| c0.get("message"))
                        .and_then(|m| m.get("content"))
                        .and_then(|c| c.as_str()) {
                        content.to_string()
                    } else {
                        format!("Unexpected response shape: {}", v)
                    }
                }
                Err(e) => format!("Failed to parse JSON response: {}", e),
            },
            Err(e) => format!("HTTP request failed: {}", e),
        }
}
