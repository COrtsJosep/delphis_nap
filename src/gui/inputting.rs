use crate::financial::*;
use crate::gui::{AppState, AppAttributes, WINDOW_HEIGHT, WINDOW_WIDTH};
use eframe::egui;
use eframe::egui::{Color32, ComboBox};
use egui::{Align, Layout, PopupCloseBehavior};
use egui_autocomplete::AutoCompleteTextEdit;
use egui_extras::*;
use strum::IntoEnumIterator;
use egui_async::{Bind, StateWithData};

impl AppState {
    fn clear_fields(&mut self) -> () {
        self.attributes = AppAttributes::default();
    }

    fn clear_transaction_fields(&mut self) -> () {
        self.attributes.transaction_category = String::default();
        self.attributes.transaction_subcategory = String::default();
        self.attributes.transaction_description = String::default();
        self.attributes.transaction_entity_id = i64::default();
        self.attributes.transaction_entity_string = String::default();
        self.attributes.transaction_account_id = i64::default();
        self.attributes.transaction_account_string = String::default();
        self.attributes.transaction_account_currency = Currency::default();
        self.attributes.transaction_type = TransactionType::default();
        self.attributes.transaction_filter = String::default();
        self.attributes.account_bind = Bind::new(true);
        self.attributes.entity_bind = Bind::new(true);
    }

    fn clear_entity_fields(&mut self) -> () {
        self.attributes.entity_name = String::default();
        self.attributes.entity_country = String::default();
        self.attributes.entity_type = EntityType::default();
        self.attributes.entity_subtype = String::default();
    }

    fn clear_account_fields(&mut self) -> () {
        self.attributes.account_name = String::default();
        self.attributes.account_country = String::default();
        self.attributes.account_currency = Currency::default();
        self.attributes.account_type = AccountType::default();
        self.attributes.account_initial_balance = f64::default();
        self.attributes.account_initial_balance_tentative = String::default();
    }

    fn are_valid_entity_fields(&self) -> bool {
        (self.attributes.entity_name.len() > 0) & (self.attributes.entity_country.len() > 0)
    }

    fn is_valid_initial_balance(&self) -> bool {
        let parsing_result = self.attributes.account_initial_balance_tentative.parse::<f64>();
        match parsing_result {
            Ok(_value) => true,
            Err(_e) => false,
        }
    }

    fn are_valid_account_fields(&self) -> bool {
        (self.attributes.account_name.len() > 0)
            & (self.attributes.account_country.len() > 0)
            & self.is_valid_initial_balance()
    }

    fn is_valid_transaction_value(&self) -> bool {
        let parsing_result = self.attributes.transaction_value_tentative.parse::<f64>();
        match parsing_result {
            Ok(_value) => true,
            Err(_e) => false,
        }
    }

    fn is_valid_transaction_currency(&mut self) -> bool {
        self.attributes.transaction_currency == self.attributes.transaction_account_currency
    }

    fn are_valid_transaction_fields(&mut self) -> bool {
        ((self.attributes.transaction_category.len() > 0)
            | (self.attributes.transaction_type.is_fund_change() & self.is_valid_transaction_currency()))
            & self.is_valid_transaction_value()
    }

    pub fn handle_show_input_entity_window(&mut self, ctx: &egui::Context) -> () {
        match self.attributes.insert_entity_bind.state() {
            StateWithData::Finished(entity_id) => {
                self.attributes.transaction_entity_id = *entity_id;
                self.clear_entity_fields();
                self.attributes.show_input_entity_window = false;
                self.attributes.insert_entity_bind.clear();
                self.attributes.poll_entity_string = true;
                self.attributes.poll_entities_data = true;
            },
            StateWithData::Failed(e) => {
                self.attributes.error_message = e.to_string();
                self.attributes.show_error_window = true; 
            },
            _ => {},
        }
                                
        ctx.show_viewport_immediate(
            egui::ViewportId::from_hash_of("input_entity_window"),
            egui::ViewportBuilder::default()
                .with_title("Input entity window")
                .with_inner_size([WINDOW_WIDTH, WINDOW_HEIGHT]),
            |ctx, class| {
                assert!(
                    class == egui::ViewportClass::Immediate,
                    "This egui backend doesn't support multiple viewports"
                );
                egui::CentralPanel::default().show_inside(ctx, |ui| {
                    egui::Grid::new("my_grid")
                        .num_columns(3)
                        .spacing([45.0, 4.0])
                        .show(ui, |ui| {
                            ui.label("Entity name:")
                                .on_hover_text("Name of the entity. For instance, the shop's name");
                            ui.text_edit_singleline(&mut self.attributes.entity_name);
                            if self.attributes.entity_name.len() > 0 {
                                ui.colored_label(
                                    Color32::from_rgb(110, 255, 110),
                                    "Valid entity name!",
                                );
                            } else {
                                ui.colored_label(
                                    Color32::from_rgb(255, 0, 0),
                                    "Please enter an entity name!",
                                );
                            }
                            ui.end_row();

                            ui.label("Entity country:")
                                .on_hover_text("Country where the entity is based.");
                            let db = self.financial_database.clone();
                            let fut = || async move { db.entity_countries().await };
                            match self.attributes.entity_countries_bind.state_or_request(fut) {
                                StateWithData::Finished(entity_countries) => { 
                                    ui.add(
                                        AutoCompleteTextEdit::new(
                                            &mut self.attributes.entity_country,
                                            entity_countries,
                                        )
                                        .max_suggestions(10)
                                        .highlight_matches(true),
                                    );
                                },
                                StateWithData::Failed(e) => { 
                                    self.attributes.error_message = e.to_string();
                                    self.attributes.show_error_window = true; 
                                },
                                _ => {},
                            };
                            if self.attributes.entity_country.len() > 0 {
                                ui.colored_label(
                                    Color32::from_rgb(110, 255, 110),
                                    "Valid entity country!",
                                );
                            } else {
                                ui.colored_label(
                                    Color32::from_rgb(255, 0, 0),
                                    "Please enter an entity country!",
                                );
                            }
                            ui.end_row();

                            ui.label("Entity type:")
                                .on_hover_text("Category of the entity.");
                            ComboBox::from_id_salt("Entity type")
                                .selected_text(format!("{}", self.attributes.entity_type))
                                .show_ui(ui, |ui| {
                                    for possible_entity_type in EntityType::iter() {
                                        ui.selectable_value(
                                            &mut self.attributes.entity_type,
                                            possible_entity_type.clone(),
                                            format!("{possible_entity_type}"),
                                        );
                                    }
                                });
                            ui.end_row();

                            ui.label("Entity subtype:")
                                .on_hover_text("Sub-category of the entity.");
                            let db = self.financial_database.clone();
                            let fut = || async move { db.entity_subtypes().await };
                            match self.attributes.entity_subtypes_bind.state_or_request(fut) {
                                StateWithData::Finished(entity_subtypes) => { 
                                    ui.add(
                                        AutoCompleteTextEdit::new(
                                            &mut self.attributes.entity_subtype,
                                            entity_subtypes,
                                        )
                                        .max_suggestions(10)
                                        .highlight_matches(true),
                                    );
                                },
                                StateWithData::Failed(e) => { 
                                    self.attributes.error_message = e.to_string();
                                    self.attributes.show_error_window = true; 
                                },
                                _ => {},
                            };
                            ui.end_row();
                        });

                    ui.separator();
                    ui.vertical_centered_justified(|ui| {
                        if self.are_valid_entity_fields() {
                            if ui.button("Add new entity").clicked() {
                                let entity: Entity = Entity::new(
                                    self.attributes.entity_name.clone(),
                                    self.attributes.entity_country.clone(),
                                    self.attributes.entity_type.clone(),
                                    self.attributes.entity_subtype.clone(),
                                );
                                let db = self.financial_database.clone();
                                let fut = async move { db.insert_entity(&entity).await };
                                self.attributes.insert_entity_bind.request(fut);
                            }
                        }
                    });
                });

                if ctx.input(|i| i.viewport().close_requested()) {
                    self.attributes.show_input_entity_window = false;
                }
            },
        );
    }
    pub fn handle_show_input_account_window(&mut self, ctx: &egui::Context) -> () {
        match self.attributes.insert_account_bind.state() {
            StateWithData::Finished(account_id) => {
                self.attributes.transaction_account_id = *account_id;
                self.clear_account_fields();
                self.attributes.insert_account_bind.clear();
                self.attributes.poll_account_data = true;
                self.attributes.poll_accounts_data = true;
                self.attributes.show_input_account_window = false;
            },
            StateWithData::Failed(e) => {
                self.attributes.error_message = e.to_string();
                self.attributes.show_error_window = true; 
            },
            _ => {},
        }
                                
        ctx.show_viewport_immediate(
            egui::ViewportId::from_hash_of("input_account_window"),
            egui::ViewportBuilder::default()
                .with_title("Input account window")
                .with_inner_size([WINDOW_WIDTH, WINDOW_HEIGHT]),
            |ctx, class| {
                assert!(
                    class == egui::ViewportClass::Immediate,
                    "This egui backend doesn't support multiple viewports"
                );

                egui::CentralPanel::default().show_inside(ctx, |ui| {
                    egui::Grid::new("my_grid")
                        .num_columns(3)
                        .spacing([45.0, 4.0])
                        //.striped(true)
                        .show(ui, |ui| {
                            ui.label("Account name: ").on_hover_text("Name of the account. For instance, the name of the bank, or the investment fund.");
                            ui.text_edit_singleline(&mut self.attributes.account_name);
                            if self.attributes.account_name.len() > 0 {
                                ui.colored_label(
                                    Color32::from_rgb(110, 255, 110),
                                    "Valid account name!",
                                );
                            } else {
                                ui.colored_label(
                                    Color32::from_rgb(255, 0, 0),
                                    "Invalid account name!",
                                );
                            }
                            ui.end_row();

                            ui.label("Account country: ").on_hover_text("Country where the account is based.");
                            let db = self.financial_database.clone();
                            let fut = || async move { db.account_countries().await };
                            match self.attributes.account_countries_bind.state_or_request(fut) {
                                StateWithData::Finished(account_countries) => { 
                                    ui.add(
                                        AutoCompleteTextEdit::new(
                                            &mut self.attributes.account_country,
                                            account_countries,
                                        )
                                        .max_suggestions(10)
                                        .highlight_matches(true),
                                    );
                                },
                                StateWithData::Failed(e) => { 
                                    self.attributes.error_message = e.to_string();
                                    self.attributes.show_error_window = true; 
                                },
                                _ => {},
                            };
                            if self.attributes.account_country.len() > 0 {
                                ui.colored_label(
                                    Color32::from_rgb(110, 255, 110),
                                    "Valid account country!",
                                );
                            } else {
                                ui.colored_label(
                                    Color32::from_rgb(255, 0, 0),
                                    "Invalid account country!",
                                );
                            }
                            ui.end_row();

                            ui.label("Account currency: ").on_hover_text("Currency of the account. If multiple, consider creating various accounts with different currencies.");
                            ComboBox::from_id_salt("Account currency")
                                .selected_text(format!("{}", self.attributes.account_currency))
                                .show_ui(ui, |ui| {
                                    for possible_account_currency in Currency::iter() {
                                        ui.selectable_value(
                                            &mut self.attributes.account_currency,
                                            possible_account_currency.clone(),
                                            format!("{possible_account_currency}"),
                                        );
                                    }
                                });
                            ui.end_row();

                            ui.label("Account type: ").on_hover_text("Category of the account.");
                            ComboBox::from_id_salt("Account type")
                                .selected_text(format!("{}", self.attributes.account_type))
                                .show_ui(ui, |ui| {
                                    for possible_account_type in AccountType::iter() {
                                        ui.selectable_value(
                                            &mut self.attributes.account_type,
                                            possible_account_type.clone(),
                                            format!("{possible_account_type}"),
                                        );
                                    }
                                });
                            ui.end_row();

                            ui.label("Account initial balance: ").on_hover_text("Amount of money stored in the account, in the given currency, in this very moment.");
                            ui.text_edit_singleline(&mut self.attributes.account_initial_balance_tentative);
                            if self.is_valid_initial_balance() {
                                ui.colored_label(
                                    Color32::from_rgb(110, 255, 110),
                                    "Valid initial balance!",
                                );
                            } else {
                                ui.colored_label(
                                    Color32::from_rgb(255, 0, 0),
                                    "Invalid initial balance!",
                                );
                            }
                            ui.end_row();
                        });

                     ui.separator();
                    ui.vertical_centered_justified(|ui| {
                       if self.are_valid_account_fields() {
                            self.attributes.account_initial_balance = self
                                .attributes
                                .account_initial_balance_tentative
                                .parse::<f64>()
                                .expect("Error parsing account initial balance");

                            if ui.button("Add new account").on_hover_text("Save account into the.financial_database.").clicked() {
                                let account: Account = Account::new(
                                    self.attributes.account_name.clone(),
                                    self.attributes.account_country.clone(),
                                    self.attributes.account_currency.clone(),
                                    self.attributes.account_type.clone(),
                                    self.attributes.account_initial_balance,
                                );
                                let db = self.financial_database.clone();
                                let fut = async move { db.insert_account(&account).await };
                                self.attributes.insert_account_bind.request(fut);
                                let db = self.financial_database.clone();
                                let fut = async move { db.refresh_after_insertion().await };
                                self.attributes.refresh_after_insertion_bind.request(fut);
                            }
                        }
                    });
                });

                if ctx.input(|i| i.viewport().close_requested()) {
                    self.attributes.show_input_account_window = false;
                }
            },
        );
    }
    pub fn handle_show_input_party_window(&mut self, ctx: &egui::Context) -> () {       
        match self.attributes.insert_party_bind.state() {
            StateWithData::Finished(_) => {
                self.clear_fields();
                self.attributes.insert_party_bind.clear();
                self.attributes.show_input_party_window = false;
            },
            StateWithData::Failed(e) => {
                self.attributes.error_message = e.to_string();
                self.attributes.show_error_window = true; 
            },
            _ => {},
        }  
        
        ctx.show_viewport_immediate(
            egui::ViewportId::from_hash_of("input_party_window"),
            egui::ViewportBuilder::default()
                .with_title("Party Creation")
                .with_inner_size([WINDOW_WIDTH / 1.5, WINDOW_HEIGHT]),
            |ctx, class| {
                assert!(
                    class == egui::ViewportClass::Immediate,
                    "This egui backend doesn't support multiple viewports"
                );

                egui::CentralPanel::default().show_inside(ctx, |ui| {
                    StripBuilder::new(ui)
                        .size(Size::exact(40.0))
                        .size(Size::remainder().at_least(100.0))
                        .size(Size::exact(40.0))
                        .vertical(|mut strip| {
                            strip.cell(|ui| {
                                ui.vertical_centered_justified(|ui| {
                                    if ui.button("Add new transaction").clicked() {
                                        self.attributes.show_input_transaction_window =
                                            self.attributes.show_input_party_window & true;
                                    }
                                });
                                ui.separator();
                            });
                            strip.cell(|ui| {
                                TableBuilder::new(ui)
                                    .columns(Column::auto().resizable(true).at_least(50.0), 6)
                                    .striped(true)
                                    .cell_layout(Layout::right_to_left(Align::Center))
                                    .header(20.0, |mut header| {
                                        for column_name in [
                                            "Transaction Type",
                                            "Value",
                                            "Currency",
                                            "Date",
                                            "Edit",
                                            "Remove",
                                        ] {
                                            header.col(|ui| {
                                                ui.strong(column_name).on_hover_text(column_name);
                                            });
                                        }
                                    })
                                    .body(|mut body| {
                                        for (i, transaction) in self.attributes.party.iter().enumerate() {
                                            body.row(30.0, |mut row| {
                                                row.col(|ui| {
                                                    ui.label(transaction.transaction_type());
                                                });
                                                row.col(|ui| {
                                                    ui.label(format!("{:.2}", transaction.value()));
                                                });
                                                row.col(|ui| {
                                                    ui.label(transaction.currency().to_string());
                                                });
                                                row.col(|ui| {
                                                    ui.label(transaction.date().to_string());
                                                });
                                                row.col(|ui| {
                                                    if ui
                                                        .button("Edit")
                                                        .on_hover_text(
                                                            "Opens the transaction editor",
                                                        )
                                                        .clicked()
                                                    {
                                                        self.attributes.transaction_toedit_i = Some(i);
                                                        self.attributes.transaction_toedit = true;
                                                    }
                                                });
                                                row.col(|ui| {
                                                    if ui
                                                        .button("Remove")
                                                        .on_hover_text(
                                                            "Removes transaction from the party",
                                                        )
                                                        .clicked()
                                                    {
                                                        self.attributes.transaction_toremove_i = Some(i);
                                                        self.attributes.transaction_toremove = true;
                                                    }
                                                });
                                            });
                                        }
                                    });
                                    if self.attributes.transaction_toedit & self.attributes.transaction_toedit_i.is_some() {
                                        let toedit_transaction: Transaction =
                                            self
                                                .attributes
                                                .party
                                                .transaction(self.attributes.transaction_toedit_i.unwrap())
                                                .unwrap() // safe because iterated over the vec
                                                .clone();
                                        
                                        match toedit_transaction {
                                            // unpack the attributes of
                                            // the transaction
                                            Transaction::Income {
                                                value,
                                                currency,
                                                date,
                                                category,
                                                subcategory,
                                                description,
                                                entity_id,
                                            } => {
                                                self.attributes.transaction_type = TransactionType::Income;
                                                self.attributes.transaction_value = value;
                                                self.attributes.transaction_value_tentative =
                                                    value.to_string();
                                                self.attributes.transaction_currency = currency;
                                                self.attributes.transaction_date = date;
                                                self.attributes.transaction_category = category;
                                                self.attributes.transaction_subcategory = subcategory;
                                                self.attributes.transaction_description = description;
                                                self.attributes.transaction_entity_id = entity_id;
                                            }
                                            Transaction::Expense {
                                                value,
                                                currency,
                                                date,
                                                category,
                                                subcategory,
                                                description,
                                                entity_id,
                                            } => {
                                                self.attributes.transaction_type =
                                                    TransactionType::Expense;
                                                self.attributes.transaction_value = value;
                                                self.attributes.transaction_value_tentative =
                                                    value.to_string();
                                                self.attributes.transaction_currency = currency;
                                                self.attributes.transaction_date = date;
                                                self.attributes.transaction_category = category;
                                                self.attributes.transaction_subcategory = subcategory;
                                                self.attributes.transaction_description = description;
                                                self.attributes.transaction_entity_id = entity_id;
                                            }
                                            Transaction::Credit {
                                                value,
                                                currency,
                                                date,
                                                account_id,
                                            } => {
                                                self.attributes.transaction_type = TransactionType::Credit;
                                                self.attributes.transaction_value = value;
                                                self.attributes.transaction_value_tentative =
                                                    value.to_string();
                                                self.attributes.transaction_currency = currency;
                                                self.attributes.transaction_date = date;
                                                self.attributes.transaction_account_id = account_id;
                                            }
                                            Transaction::Debit {
                                                value,
                                                currency,
                                                date,
                                                account_id,
                                            } => {
                                                self.attributes.transaction_type = TransactionType::Debit;
                                                self.attributes.transaction_value = value;
                                                self.attributes.transaction_value_tentative =
                                                    value.to_string();
                                                self.attributes.transaction_currency = currency;
                                                self.attributes.transaction_date = date;
                                                self.attributes.transaction_account_id = account_id;
                                            }
                                        }
                                        self.attributes.poll_account_data = true;
                                        self.attributes.poll_entity_string = true;
                                        self.attributes.transaction_toedit = false;
                                        self.attributes.show_input_transaction_window = true;
                                    }
                                    if self.attributes.transaction_toremove & self.attributes.transaction_toremove_i.is_some() {
                                        self.attributes.party.remove(self.attributes.transaction_toremove_i.unwrap());
                                        self.attributes.transaction_toremove = false;
                                    }
                            });
                            strip.cell(|ui| {
                                ui.separator();
                                ui.vertical_centered_justified(|ui| {
                                    if self.attributes.party.is_valid() {
                                        if ui.button("Add party").clicked() {
                                            let db = self.financial_database.clone();
                                            let mut party = self.attributes.party.clone();
                                            let fut = async move { db.insert_party(&mut party).await };
                                            self.attributes.insert_party_bind.request(fut);
                                        }
                                    }
                                });
                            });
                        });
                });
                if ctx.input(|i| i.viewport().close_requested()) {
                    self.clear_fields();
                }
            },
        );
    }
    pub fn handle_show_input_transaction_window(&mut self, ctx: &egui::Context) -> () {
        if self.attributes.poll_entity_string {
            self.attributes.poll_entity_string = false;
            let db = self.financial_database.clone();
            let transaction_entity_id = self.attributes.transaction_entity_id;
            let fut = async move { db.entity(transaction_entity_id).await };
            self.attributes.entity_bind.request(fut);
        }
        match self.attributes.entity_bind.state() {
            StateWithData::Finished(transaction_entity) => {
                self.attributes.transaction_entity_string = transaction_entity.to_string();
            },
            StateWithData::Failed(e) => {
                self.attributes.error_message = e.to_string();
                self.attributes.show_error_window = true;
            },
            _ => {},
        }
        
        if self.attributes.poll_account_data {
            self.attributes.poll_account_data = false;
            let db = self.financial_database.clone();
            let transaction_account_id = self.attributes.transaction_account_id;
            let fut = async move { db.account(transaction_account_id).await };
            self.attributes.account_bind.request(fut);
        }
        match self.attributes.account_bind.state() {
            StateWithData::Finished(transaction_account) => {
                self.attributes.transaction_account_string = transaction_account.to_string();
                self.attributes.transaction_account_currency = transaction_account.currency().clone();
            },
            StateWithData::Failed(e) => {
                self.attributes.error_message = e.to_string();
                self.attributes.show_error_window = true;
            },
            _ => {},
        }
        
        if self.attributes.poll_accounts_data {
            self.attributes.poll_accounts_data = false;
            let db = self.financial_database.clone();
            let currency = self.attributes.transaction_currency.clone();

            let fut = async move { 
                let account_ids = db.iter_account_ids().await?;
                let mut accounts = Vec::new();
                for account_id in account_ids {
                    let account = db.account(account_id).await?;
                    if account.currency() == &currency {
                        accounts.push((account_id, account));
                    }
                }
                Ok(accounts) 
            };
            self.attributes.accounts_bind.request(fut);
        }
        
        if self.attributes.poll_entities_data {
            self.attributes.poll_entities_data = false;
            let db = self.financial_database.clone();

            let fut = async move { 
                let entity_ids = db.iter_entity_ids().await?;
                let mut entities = Vec::new();
                for entity_id in entity_ids {
                    let entity = db.entity(entity_id).await?;
                    entities.push((entity_id, entity));
                }
                Ok(entities)
            };
            self.attributes.entities_bind.request(fut);
        }
        
        if self.attributes.poll_transaction_categories {
            self.attributes.poll_transaction_categories = false;
            let db = self.financial_database.clone();
            let transaction_type = self.attributes.transaction_type.clone();
            let fut = async move { db.transaction_categories(&transaction_type).await };
            
            self.attributes.transaction_categories_bind.request(fut);
        }
        
        if self.attributes.poll_transaction_subcategories {
            self.attributes.poll_transaction_subcategories = false;
            let db = self.financial_database.clone();
            let transaction_type = self.attributes.transaction_type.clone();
            let transaction_category = self.attributes.transaction_category.clone();
            let fut = async move { db.transaction_subcategories(&transaction_type, transaction_category).await };
            
            self.attributes.transaction_subcategories_bind.request(fut);
        }

        ctx.show_viewport_immediate(
            egui::ViewportId::from_hash_of("input_transaction_window"),
            egui::ViewportBuilder::default()
                .with_title("Input transaction window")
                .with_inner_size([WINDOW_WIDTH * 1.1, WINDOW_HEIGHT]),
            |ctx, class| {
                assert!(
                    class == egui::ViewportClass::Immediate,
                    "This egui backend doesn't support multiple viewports"
                );

                egui::CentralPanel::default().show_inside(ctx, |ui| {
                    egui::Grid::new("my_grid")
                        .num_columns(3)
                        .spacing([45.0, 4.0])
                        .min_col_width(150.0)
                        .show(ui, |ui| {
                            ui.label("Transaction type:")
                                .on_hover_text("Category of the transaction");
                            // TODO: Consider adding much more detail to the hover text. This is an
                            // important point!
                            ui.horizontal(|ui| {
                                for transaction_type in TransactionType::iter() {
                                    if ui.selectable_value(
                                        &mut self.attributes.transaction_type,
                                        transaction_type.clone(),
                                        transaction_type.to_string(),
                                        ).clicked() {
                                        self.attributes.poll_transaction_categories = true;   
                                    }
                                }
                            });
                            ui.end_row();

                            ui.label("Transaction value:")
                                .on_hover_text("Monetary value of the transaction.");
                            ui.text_edit_singleline(&mut self.attributes.transaction_value_tentative);
                            if self.is_valid_transaction_value() {
                                ui.colored_label(
                                    Color32::from_rgb(110, 255, 110),
                                    "Valid transaction value!",
                                );
                            } else {
                                ui.colored_label(
                                    Color32::from_rgb(255, 0, 0),
                                    "Invalid transaction value!",
                                );
                            }
                            ui.end_row();

                            ui.label("Transaction currency: ")
                                .on_hover_text("Currency of the transaction.");
                            ComboBox::from_id_salt("Transaction currency")
                                .selected_text(format!("{}", self.attributes.transaction_currency))
                                .show_ui(ui, |ui| {
                                    for possible_transaction_currency in Currency::iter() {
                                        if ui.selectable_value(
                                                &mut self.attributes.transaction_currency,
                                                possible_transaction_currency.clone(),
                                                format!("{possible_transaction_currency}"),
                                            ).clicked() {
                                            self.attributes.poll_accounts_data = true;
                                        };
                                    }
                                });
                            if !self.is_valid_transaction_currency()
                                & self.attributes.transaction_type.is_fund_change()
                            {
                                ui.colored_label(
                                    Color32::from_rgb(255, 0, 0),
                                    "Mismatch between transaction and account currencies!",
                                );
                            }
                            ui.end_row();

                            ui.label("Transaction date:")
                                .on_hover_text("Date in which the transaction happened.");
                            ui.add(DatePickerButton::new(&mut self.attributes.transaction_date));
                            ui.end_row();

                            if self.attributes.transaction_type.is_fund_change() {
                                ui.label("Transaction account:")
                                    .on_hover_text("Account that is affected by the transaction.");
                                ComboBox::from_id_salt("Transaction account")
                                    .selected_text(format!("{}", self.attributes.transaction_account_string))
                                    .show_ui(ui, |ui| {
                                        match self.attributes.accounts_bind.state() {
                                            StateWithData::Finished(accounts) => {
                                                for (account_id, account) in accounts {
                                                    if ui.selectable_value(
                                                        &mut self.attributes.transaction_account_id,
                                                        *account_id,  // Use the account_id from the loop
                                                        format!("{}", account.to_string()),
                                                    ).clicked() {
                                                        self.attributes.poll_account_data = true;
                                                    }
                                                }
                                            },
                                            StateWithData::Pending => {
                                                ui.spinner();
                                            },
                                            StateWithData::Failed(e) => {
                                                self.attributes.error_message = e.to_string();
                                                self.attributes.show_error_window = true;
                                            },
                                            _ => {},
                                        }
                                    });
                                if ui.button("Add new account").clicked() {
                                    self.attributes.show_input_account_window = true;
                                }
                                ui.end_row();

                                ui.label("");
                                ui.end_row();

                                ui.label("");
                                ui.end_row();

                                ui.label("");
                                ui.end_row();
                            } else {
                                // it is not fund change
                                ui.label("Transaction entity:")
                                    .on_hover_text("Entity with whom the transaction is made.");
                                ComboBox::from_id_salt("Transaction entity")
                                    .selected_text(format!("{}", self.attributes.transaction_entity_string))
                                    .close_behavior(PopupCloseBehavior::CloseOnClick)
                                    .show_ui(ui, |ui| {
                                        // Filter input
                                        let response = ui.text_edit_singleline(&mut self.attributes.transaction_filter);
                                        response.request_focus();
                                        
                                        match self.attributes.entities_bind.state() {
                                            StateWithData::Finished(entities) => {
                                                let mut i: i64 = 0;
                                                for (entity_id, entity) in entities {
                                                    let entity_string = entity.to_string();
                                                    if entity_string.contains(&self.attributes.transaction_filter) & (i < 20) {
                                                        if ui.selectable_value(
                                                            &mut self.attributes.transaction_entity_id,
                                                            *entity_id,
                                                            entity_string,
                                                        ).clicked() {
                                                            self.attributes.poll_entity_string = true;
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                            },
                                            StateWithData::Pending => {
                                                ui.spinner();
                                            },
                                            StateWithData::Failed(e) => {
                                                self.attributes.error_message = e.to_string();
                                                self.attributes.show_error_window = true;
                                            },
                                            _ => {},
                                        }
                                    });
                                if ui.button("Add new entity").clicked() {
                                    self.attributes.show_input_entity_window = true;
                                }
                                ui.end_row();

                                ui.label("Transaction category:")
                                    .on_hover_text("Category of the transaction.");

                                match self.attributes.transaction_categories_bind.state() {
                                    StateWithData::Finished(transaction_categories) => { 
                                        if ui.add(
                                            AutoCompleteTextEdit::new(
                                                &mut self.attributes.transaction_category,
                                                transaction_categories,
                                            )
                                            .max_suggestions(10)
                                            .highlight_matches(true),
                                        ).lost_focus() {
                                            self.attributes.poll_transaction_subcategories = true;
                                        };
                                    },
                                    StateWithData::Failed(e) => { 
                                        self.attributes.error_message = e.to_string();
                                        self.attributes.show_error_window = true; 
                                    },
                                    _ => {},
                                };
                                if self.attributes.transaction_category.len() > 0 {
                                    ui.colored_label(
                                        Color32::from_rgb(110, 255, 110),
                                        "Valid transaction category!",
                                    );
                                } else {
                                    ui.colored_label(
                                        Color32::from_rgb(255, 0, 0),
                                        "Please enter a transaction category!",
                                    );
                                }

                                ui.end_row();

                                ui.label("Transaction subcategory:")
                                    .on_hover_text("Subcategory of the transaction.");
                                match self.attributes.transaction_subcategories_bind.state() {
                                    StateWithData::Finished(transaction_subcategories) => { 
                                        ui.add(
                                            AutoCompleteTextEdit::new(
                                                &mut self.attributes.transaction_subcategory,
                                                transaction_subcategories,
                                            )
                                            .max_suggestions(10)
                                            .highlight_matches(true),
                                        );
                                    },
                                    StateWithData::Failed(e) => { 
                                        self.attributes.error_message = e.to_string();
                                        self.attributes.show_error_window = true; 
                                    },
                                    _ => {},
                                };
                                ui.end_row();

                                ui.label("Transaction description:")
                                    .on_hover_text("Text description of the transaction.");
                                ui.text_edit_singleline(&mut self.attributes.transaction_description);
                                ui.end_row();
                            }
                        });

                    ui.separator();
                    ui.vertical_centered_justified(|ui| {
                        if self.are_valid_transaction_fields() {
                            self.attributes.transaction_value = self
                                .attributes
                                .transaction_value_tentative
                                .parse::<f64>()
                                .expect("Error parsing transaction value");

                            let transaction: Transaction = match self.attributes.transaction_type {
                                TransactionType::Income => Transaction::Income {
                                    value: self.attributes.transaction_value,
                                    currency: self.attributes.transaction_currency.clone(),
                                    date: self.attributes.transaction_date,
                                    category: self.attributes.transaction_category.clone(),
                                    subcategory: self.attributes.transaction_subcategory.clone(),
                                    description: self.attributes.transaction_description.clone(),
                                    entity_id: self.attributes.transaction_entity_id,
                                },
                                TransactionType::Expense => Transaction::Expense {
                                    value: self.attributes.transaction_value,
                                    currency: self.attributes.transaction_currency.clone(),
                                    date: self.attributes.transaction_date,
                                    category: self.attributes.transaction_category.clone(),
                                    subcategory: self.attributes.transaction_subcategory.clone(),
                                    description: self.attributes.transaction_description.clone(),
                                    entity_id: self.attributes.transaction_entity_id,
                                },
                                TransactionType::Credit => Transaction::Credit {
                                    value: self.attributes.transaction_value,
                                    currency: self.attributes.transaction_currency.clone(),
                                    date: self.attributes.transaction_date,
                                    account_id: self.attributes.transaction_account_id,
                                },
                                TransactionType::Debit => Transaction::Debit {
                                    value: self.attributes.transaction_value,
                                    currency: self.attributes.transaction_currency.clone(),
                                    date: self.attributes.transaction_date,
                                    account_id: self.attributes.transaction_account_id,
                                },
                            };

                            if ui.button("Add transaction").clicked() {
                                match self.attributes.transaction_toedit_i {
                                    Some(i) => {
                                        self.attributes.party.remove(i);
                                        self.attributes.transaction_toedit = false;
                                        },
                                    None => {},
                                }
                                self.attributes.party.add_transaction(transaction);
                                self.attributes.transaction_toedit_i = None;
                                self.clear_transaction_fields();
                                
                                let db = self.financial_database.clone();
                                let fut = async move { db.refresh_after_insertion().await };
                                self.attributes.refresh_after_insertion_bind.request(fut);

                                self.attributes.show_input_transaction_window = false;
                            }
                        } else {
                            ui.label("Invalid transaction fields");
                        }
                    });
                });
                if ctx.input(|i| i.viewport().close_requested()) {
                    self.attributes.show_input_transaction_window = false;
                }
            },
        )
    }
}
