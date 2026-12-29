use macroquad::prelude::*;
use phone_flipper::{Brand, Game, MarketFilter, Os, RepairQuality, Tab, MODELS};

const BACKGROUND: Color = Color::new(0.055, 0.075, 0.11, 1.0);
const PANEL: Color = Color::new(0.10, 0.13, 0.18, 1.0);
const MUTED: Color = Color::new(0.62, 0.68, 0.76, 1.0);
const ACCENT: Color = Color::new(0.27, 0.73, 0.56, 1.0);

#[macroquad::main("Телефонный флип")]
async fn main() {
    let font = load_ttf_font_from_bytes(include_bytes!("../assets/Roboto-Variable.ttf"))
        .expect("Не удалось загрузить встроенный шрифт Roboto");
    set_default_font(font);

    let mut game = Game::new();
    loop {
        clear_background(BACKGROUND);
        let width = screen_width();
        draw_header(&game, width);
        draw_tabs(&mut game, width);
        match game.tab {
            Tab::Market => draw_market(&mut game, width),
            Tab::Workshop => draw_workshop(&mut game, width),
        }
        draw_footer(&mut game, width);
        next_frame().await;
    }
}

fn draw_header(game: &Game, width: f32) {
    draw_rectangle(0.0, 0.0, width, 82.0, Color::new(0.075, 0.105, 0.15, 1.0));
    draw_text("ТЕЛЕФОННЫЙ ФЛИП", 20.0, 30.0, 22.0, WHITE);
    draw_text(
        &format!(
            "День {}   Репутация {}   Расходы 1 500 ₽/день",
            game.day, game.reputation
        ),
        20.0,
        53.0,
        13.0,
        MUTED,
    );
    draw_text(&game.trend_message, 20.0, 73.0, 12.0, ACCENT);
    let cash = format!("{} ₽", game.cash);
    let cash_width = measure_text(&cash, None, 20, 1.0).width;
    draw_text(&cash, width - cash_width - 20.0, 34.0, 20.0, ACCENT);
}

fn draw_tabs(game: &mut Game, width: f32) {
    let y = 85.0;
    let gap = 8.0;
    let button_width = (width - 40.0 - gap) / 2.0;
    if button(
        20.0,
        y,
        button_width,
        42.0,
        "Рынок",
        game.tab == Tab::Market,
    ) {
        game.tab = Tab::Market;
    }
    if button(
        20.0 + button_width + gap,
        y,
        button_width,
        42.0,
        &format!("Мастерская ({})", game.inventory.len()),
        game.tab == Tab::Workshop,
    ) {
        game.tab = Tab::Workshop;
    }
}

fn draw_market(game: &mut Game, width: f32) {
    let filter_width = (width - 44.0) / 3.0;
    for (index, (filter, label)) in [
        (MarketFilter::All, "Все"),
        (MarketFilter::Ios, "iPhone"),
        (MarketFilter::Android, "Android"),
    ]
    .iter()
    .enumerate()
    {
        let x = 16.0 + index as f32 * (filter_width + 6.0);
        if button(
            x,
            132.0,
            filter_width,
            26.0,
            label,
            game.market_filter == *filter,
        ) {
            game.set_market_filter(*filter);
        }
    }

    let page_count = game.market_page_count();
    game.market_page = game.market_page.min(page_count - 1);
    draw_text(
        &format!(
            "{} лотов · страница {}/{}",
            match game.market_filter {
                MarketFilter::All => "Все",
                MarketFilter::Ios => "iPhone",
                MarketFilter::Android => "Android",
            },
            game.market_page + 1,
            page_count
        ),
        20.0,
        177.0,
        16.0,
        WHITE,
    );
    if button(width - 100.0, 158.0, 34.0, 25.0, "<", game.market_page == 0) {
        game.market_page = game.market_page.saturating_sub(1);
    }
    if button(
        width - 58.0,
        158.0,
        34.0,
        25.0,
        ">",
        game.market_page + 1 >= page_count,
    ) {
        game.market_page = (game.market_page + 1).min(page_count - 1);
    }

    let card_x = 16.0;
    let card_width = width - 32.0;
    let card_height = ((screen_height() - 300.0) / 3.0).clamp(125.0, 182.0);
    let scale = (card_height / 190.0).clamp(0.8, 1.0);
    let visible_indices = game.visible_market_indices();
    for (slot, &index) in visible_indices.iter().enumerate() {
        let y = 184.0 + slot as f32 * (card_height + 8.0 * scale);
        let offer = game.market[index].clone();
        panel(card_x, y, card_width, card_height);
        let model = MODELS[offer.model];
        draw_phone(
            card_x + 13.0,
            y + 32.0 * scale,
            0.66 * scale,
            offer.model,
            offer.battery_health,
        );
        let details_x = card_x + 76.0;
        draw_text(model.name, details_x, y + 25.0 * scale, 21.0 * scale, WHITE);
        draw_text(
            &format!("{}  ·  {} ГБ", model.os, offer.storage_gb),
            details_x,
            y + 46.0 * scale,
            14.0 * scale,
            MUTED,
        );
        draw_text(
            offer.condition.name(),
            details_x,
            y + 66.0 * scale,
            13.0 * scale,
            MUTED,
        );
        draw_battery_meter(
            details_x,
            y + 73.0 * scale,
            card_width - 100.0,
            offer.battery_health,
        );
        let fault_label = if offer.inspected {
            offer
                .faults
                .iter()
                .map(|fault| fault.name())
                .collect::<Vec<_>>()
                .join(", ")
        } else {
            "Скрытые неисправности".to_owned()
        };
        let fault_lines = wrap_message(&fault_label, card_width - 100.0, 11.0);
        for (line_index, line) in fault_lines.iter().take(2).enumerate() {
            draw_text(
                line,
                details_x,
                y + (98.0 + line_index as f32 * 12.0) * scale,
                11.0 * scale,
                MUTED,
            );
        }
        draw_text(
            &format!("Цена: {} ₽", offer.price),
            details_x,
            y + 127.0 * scale,
            18.0 * scale,
            ACCENT,
        );

        let button_height = 34.0 * scale;
        let button_y = y + card_height - button_height - 2.0 * scale;
        let action_width = (card_width - 32.0) / 3.0;
        if button(
            card_x + 12.0,
            button_y,
            action_width,
            button_height,
            "Купить",
            false,
        ) {
            game.buy(index);
            return;
        }
        let haggle_x = card_x + 16.0 + action_width;
        let haggle_label = if offer.seller_patience == 0 {
            "Торг закрыт"
        } else {
            "Торг"
        };
        if button(
            haggle_x,
            button_y,
            action_width,
            button_height,
            haggle_label,
            offer.seller_patience == 0,
        ) {
            game.negotiate(index);
            return;
        }
        let inspect_label = if offer.inspected {
            "Проверено"
        } else {
            "Осмотр 700"
        };
        if button(
            haggle_x + action_width + 6.0,
            button_y,
            action_width,
            button_height,
            inspect_label,
            offer.inspected,
        ) {
            game.inspect(index);
        }
    }
}

fn draw_workshop(game: &mut Game, width: f32) {
    draw_text("Мастерская", 20.0, 151.0, 22.0, WHITE);
    let quality_label = format!("Детали: {}", game.repair_quality.name());
    if button(
        width - 162.0,
        132.0,
        146.0,
        27.0,
        &quality_label,
        game.repair_quality == RepairQuality::Original,
    ) {
        game.toggle_repair_quality();
    }
    if game.inventory.is_empty() {
        draw_text(
            "Пока пусто. Найди выгодный лот на рынке.",
            20.0,
            190.0,
            16.0,
            MUTED,
        );
        return;
    }

    let card_x = 16.0;
    let card_width = width - 32.0;
    let card_height = ((screen_height() - 271.0) / 3.0).clamp(135.0, 190.0);
    let scale = (card_height / 190.0).clamp(0.8, 1.0);
    for index in 0..game.inventory.len() {
        let y = 163.0 + index as f32 * (card_height + 8.0 * scale);
        let phone = game.inventory[index].clone();
        panel(card_x, y, card_width, card_height);
        let model = MODELS[phone.model];
        draw_phone(
            card_x + 13.0,
            y + 32.0 * scale,
            0.66 * scale,
            phone.model,
            phone.battery_health,
        );
        let details_x = card_x + 76.0;
        draw_text(model.name, details_x, y + 25.0 * scale, 21.0 * scale, WHITE);
        draw_text(
            &format!("{}  ·  {} ГБ", model.os, phone.storage_gb),
            details_x,
            y + 46.0 * scale,
            14.0 * scale,
            MUTED,
        );
        draw_text(
            phone.condition.name(),
            details_x,
            y + 66.0 * scale,
            13.0 * scale,
            MUTED,
        );
        draw_battery_meter(
            details_x,
            y + 73.0 * scale,
            card_width - 100.0,
            phone.battery_health,
        );
        let status = if !phone.inspected {
            "Диагностика ещё не проводилась".to_owned()
        } else if phone.faults.is_empty() {
            "Аппаратных неисправностей нет".to_owned()
        } else {
            let first_fault = phone.faults[0].name();
            if phone.faults.len() > 1 {
                format!("{} и ещё {}", first_fault, phone.faults.len() - 1)
            } else {
                first_fault.to_owned()
            }
        };
        let status_lines = wrap_message(&status, card_width - 100.0, 11.0);
        for (line_index, line) in status_lines.iter().take(2).enumerate() {
            draw_text(
                line,
                details_x,
                y + (98.0 + line_index as f32 * 12.0) * scale,
                11.0 * scale,
                MUTED,
            );
        }
        let mod_status = if !phone.inspected {
            "Сначала проверь аппарат"
        } else if phone.modified {
            "Модификация: гарантия потеряна"
        } else {
            match model.os {
                Os::Ios => "Доступен условный jailbreak",
                Os::Android => "Доступен условный root",
            }
        };
        draw_text(
            mod_status,
            details_x,
            y + 124.0 * scale,
            11.0 * scale,
            MUTED,
        );
        draw_text(
            &format!("Оценка продажи: {} ₽", game.estimate_sale(&phone)),
            details_x,
            y + 140.0 * scale,
            14.0 * scale,
            ACCENT,
        );

        let button_height = 32.0 * scale;
        let button_y = y + card_height - button_height - 3.0 * scale;
        let gap = 6.0;
        let button_width = (card_width - 28.0 - gap * 2.0) / 3.0;
        if button(
            card_x + 10.0,
            button_y,
            button_width,
            button_height,
            if !phone.inspected {
                "Диагностика"
            } else if !phone.faults.is_empty() {
                "Ремонт"
            } else {
                "Исправен"
            },
            phone.inspected && phone.faults.is_empty(),
        ) {
            if phone.inspected {
                game.repair(index);
            } else {
                game.diagnose_phone(index);
            }
        }
        if button(
            card_x + 14.0 + button_width + gap,
            button_y,
            button_width,
            button_height,
            if !phone.inspected {
                "Сначала тест"
            } else if phone.modified {
                "Есть"
            } else {
                "Мод."
            },
            phone.modified,
        ) {
            if phone.inspected {
                game.modify(index);
            } else {
                game.notice = "Сначала проведи диагностику телефона.".to_owned();
            }
        }
        if button(
            card_x + 18.0 + button_width * 2.0 + gap * 2.0,
            button_y,
            button_width,
            button_height,
            "Продать",
            false,
        ) {
            game.sell(index);
            return;
        }
    }
}

fn draw_footer(game: &mut Game, width: f32) {
    let toast_y = screen_height() - 80.0;
    draw_rectangle(16.0, toast_y, width - 32.0, 34.0, PANEL);
    draw_rectangle_lines(
        16.0,
        toast_y,
        width - 32.0,
        34.0,
        1.0,
        Color::new(0.22, 0.27, 0.34, 1.0),
    );
    let lines = wrap_message(&game.notice, width - 48.0, 12.0);
    for (line_index, line) in lines.iter().take(2).enumerate() {
        draw_text(
            line,
            24.0,
            toast_y + 14.0 + line_index as f32 * 13.0,
            12.0,
            MUTED,
        );
    }
    if button(
        width - 132.0,
        screen_height() - 40.0,
        116.0,
        28.0,
        "Следующий день",
        false,
    ) {
        game.next_day();
    }
}

fn wrap_message(text: &str, max_width: f32, font_size: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let candidate = if current.is_empty() {
            word.to_owned()
        } else {
            format!("{current} {word}")
        };
        if !current.is_empty()
            && measure_text(&candidate, None, font_size as u16, 1.0).width > max_width
        {
            lines.push(std::mem::take(&mut current));
            current.push_str(word);
        } else {
            current = candidate;
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

fn panel(x: f32, y: f32, width: f32, height: f32) {
    draw_rectangle(
        x + 2.0,
        y + 3.0,
        width,
        height,
        Color::new(0.025, 0.035, 0.05, 0.7),
    );
    draw_rectangle(x, y, width, height, PANEL);
    draw_rectangle(x, y, 3.0, height, ACCENT);
    draw_rectangle_lines(x, y, width, height, 1.0, Color::new(0.22, 0.27, 0.34, 1.0));
}

fn draw_phone(x: f32, y: f32, scale: f32, model: usize, battery_health: u8) {
    let width = 50.0 * scale;
    let height = 94.0 * scale;
    let specs = MODELS[model];
    let (body, screen) = match specs.brand {
        Brand::Apple => (
            Color::new(0.70, 0.76, 0.83, 1.0),
            Color::new(0.22, 0.41, 0.68, 1.0),
        ),
        Brand::Samsung => (
            Color::new(0.40, 0.48, 0.68, 1.0),
            Color::new(0.24, 0.40, 0.72, 1.0),
        ),
        Brand::Google => (
            Color::new(0.34, 0.65, 0.57, 1.0),
            Color::new(0.23, 0.58, 0.51, 1.0),
        ),
        Brand::Xiaomi => (
            Color::new(0.86, 0.49, 0.26, 1.0),
            Color::new(0.75, 0.36, 0.23, 1.0),
        ),
        Brand::OnePlus => (
            Color::new(0.73, 0.30, 0.34, 1.0),
            Color::new(0.64, 0.25, 0.35, 1.0),
        ),
        Brand::Motorola => (
            Color::new(0.40, 0.60, 0.76, 1.0),
            Color::new(0.24, 0.43, 0.69, 1.0),
        ),
        Brand::Nothing => (
            Color::new(0.73, 0.77, 0.82, 1.0),
            Color::new(0.49, 0.57, 0.66, 1.0),
        ),
    };
    draw_rectangle(
        x + 2.0,
        y + 3.0,
        width,
        height,
        Color::new(0.01, 0.02, 0.03, 0.6),
    );
    draw_rectangle(x, y + 4.0 * scale, width, height, body);
    draw_rectangle(
        x + 4.0 * scale,
        y + 8.0 * scale,
        width - 8.0 * scale,
        height - 16.0 * scale,
        Color::new(0.12, 0.16, 0.20, 1.0),
    );
    let camera_panel_height = 29.0 * scale;
    draw_rectangle(
        x + 5.0 * scale,
        y + 10.0 * scale,
        20.0 * scale,
        camera_panel_height,
        Color::new(0.09, 0.11, 0.15, 0.95),
    );
    for camera in 0..specs.cameras.min(4) {
        let column = camera % 2;
        let row = camera / 2;
        let camera_x = x + (10.0 + column as f32 * 9.0) * scale;
        let camera_y = y + (15.0 + row as f32 * 10.0) * scale;
        draw_circle(
            camera_x,
            camera_y,
            3.5 * scale,
            Color::new(0.025, 0.04, 0.06, 1.0),
        );
        draw_circle(
            camera_x,
            camera_y,
            1.6 * scale,
            Color::new(0.22, 0.55, 0.75, 1.0),
        );
    }
    let brand_mark = match specs.brand {
        Brand::Apple => "A",
        Brand::Samsung => "S",
        Brand::Google => "G",
        Brand::Xiaomi => "mi",
        Brand::OnePlus => "1+",
        Brand::Motorola => "M",
        Brand::Nothing => "N",
    };
    draw_text(
        brand_mark,
        x + width * 0.43,
        y + height * 0.72,
        9.0 * scale,
        Color::new(0.84, 0.87, 0.9, 0.8),
    );
    draw_rectangle(
        x + width * 0.76,
        y + 40.0 * scale,
        1.4 * scale,
        9.0 * scale,
        Color::new(0.85, 0.88, 0.93, 0.8),
    );
    let health_color = if battery_health < 75 {
        Color::new(0.95, 0.30, 0.24, 1.0)
    } else {
        screen
    };
    draw_circle(
        x + width * 0.76,
        y + height * 0.76,
        2.0 * scale,
        health_color,
    );
    draw_rectangle_lines(
        x,
        y + 4.0 * scale,
        width,
        height,
        1.0,
        Color::new(0.72, 0.79, 0.88, 0.8),
    );
}

fn draw_battery_meter(x: f32, y: f32, width: f32, health: u8) {
    draw_text(&format!("АКБ {}%", health), x, y + 11.0, 11.0, MUTED);
    let bar_x = x + 56.0;
    let bar_width = (width - 56.0).max(25.0);
    draw_rectangle(
        bar_x,
        y + 4.0,
        bar_width,
        7.0,
        Color::new(0.18, 0.23, 0.29, 1.0),
    );
    let color = if health < 75 {
        Color::new(0.91, 0.42, 0.34, 1.0)
    } else {
        ACCENT
    };
    draw_rectangle(
        bar_x,
        y + 4.0,
        bar_width * health as f32 / 100.0,
        7.0,
        color,
    );
}

fn button(x: f32, y: f32, width: f32, height: f32, label: &str, selected: bool) -> bool {
    let (mouse_x, mouse_y) = mouse_position();
    let hovered = mouse_x >= x && mouse_x <= x + width && mouse_y >= y && mouse_y <= y + height;
    let color = if selected {
        ACCENT
    } else if hovered {
        Color::new(0.20, 0.28, 0.35, 1.0)
    } else {
        Color::new(0.15, 0.20, 0.27, 1.0)
    };
    draw_rectangle(x, y, width, height, color);
    let font_size = 15;
    let text_width = measure_text(label, None, font_size, 1.0).width;
    draw_text(
        label,
        x + (width - text_width) / 2.0,
        y + height / 2.0 + font_size as f32 * 0.34,
        font_size as f32,
        WHITE,
    );
    is_mouse_button_pressed(MouseButton::Left) && hovered
}
