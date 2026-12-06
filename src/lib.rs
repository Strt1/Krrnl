//! ChargeWatch Android application and battery telemetry.
use macroquad::prelude::*;
use std::fs;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChargeState {
    Charging,
    Full,
    Discharging,
    NotCharging,
    Unknown,
}

impl ChargeState {
    fn from_sysfs(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "charging" => Self::Charging,
            "full" => Self::Full,
            "discharging" => Self::Discharging,
            "not charging" => Self::NotCharging,
            _ => Self::Unknown,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Charging => "Mengisi daya",
            Self::Full => "Penuh",
            Self::Discharging => "Tidak mengisi",
            Self::NotCharging => "Terhubung, tidak mengisi",
            Self::Unknown => "Status tidak diketahui",
        }
    }

    fn color(self) -> Color {
        match self {
            Self::Charging | Self::Full => Color::from_rgba(80, 210, 145, 255),
            Self::Discharging | Self::NotCharging => Color::from_rgba(255, 178, 76, 255),
            Self::Unknown => Color::from_rgba(170, 180, 195, 255),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BatteryReading {
    capacity: u8,
    state: ChargeState,
}

fn parse_capacity(value: &str) -> Option<u8> {
    value
        .trim()
        .parse::<u8>()
        .ok()
        .filter(|capacity| *capacity <= 100)
}

fn read_battery() -> Option<BatteryReading> {
    let roots = [
        "/sys/class/power_supply/battery",
        "/sys/class/power_supply/Battery",
    ];

    for root in roots {
        let capacity = fs::read_to_string(format!("{root}/capacity"))
            .ok()
            .and_then(|value| parse_capacity(&value));
        if let Some(capacity) = capacity {
            let state = fs::read_to_string(format!("{root}/status"))
                .map(|value| ChargeState::from_sysfs(&value))
                .unwrap_or(ChargeState::Unknown);
            return Some(BatteryReading { capacity, state });
        }
    }
    None
}

fn advice(reading: Option<BatteryReading>) -> &'static str {
    match reading.map(|reading| reading.state) {
        Some(ChargeState::Charging) => {
            "Daya sedang masuk. Pantau apakah persentase tetap naik saat bermain."
        }
        Some(ChargeState::Full) => "Baterai penuh. Perilaku pengisian selanjutnya diatur perangkat.",
        Some(ChargeState::Discharging) => {
            "Baterai berkurang. Coba charger dan kabel yang sesuai; kurangi beban game."
        }
        Some(ChargeState::NotCharging) => {
            "Charger terdeteksi, tetapi baterai tidak mengisi. Periksa suhu dan pengaturan perangkat."
        }
        Some(ChargeState::Unknown) | None => {
            "Perangkat tidak menyediakan status baterai untuk aplikasi ini."
        }
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "ChargeWatch".to_owned(),
        window_width: 420,
        window_height: 760,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut reading = read_battery();
    let mut last_refresh = Instant::now();

    loop {
        if last_refresh.elapsed() >= Duration::from_secs(3) {
            reading = read_battery();
            last_refresh = Instant::now();
        }

        clear_background(Color::from_rgba(13, 19, 31, 255));
        let width = screen_width();
        let scale = (width / 420.0).clamp(0.78, 1.25);
        let margin = 24.0 * scale;
        let card_width = width - margin * 2.0;

        draw_text_ex(
            "ChargeWatch",
            margin,
            54.0 * scale,
            TextParams {
                font_size: (30.0 * scale) as u16,
                color: WHITE,
                ..Default::default()
            },
        );
        draw_text_ex(
            "Monitor pengisian saat bermain",
            margin,
            82.0 * scale,
            TextParams {
                font_size: (15.0 * scale) as u16,
                color: Color::from_rgba(170, 180, 195, 255),
                ..Default::default()
            },
        );

        let card_y = 120.0 * scale;
        let card_height = 230.0 * scale;
        draw_rectangle(
            margin,
            card_y,
            card_width,
            card_height,
            Color::from_rgba(26, 35, 51, 255),
        );

        match reading {
            Some(battery) => {
                draw_text_ex(
                    &format!("{}%", battery.capacity),
                    margin + 22.0 * scale,
                    card_y + 83.0 * scale,
                    TextParams {
                        font_size: (56.0 * scale) as u16,
                        color: WHITE,
                        ..Default::default()
                    },
                );

                let bar_x = margin + 22.0 * scale;
                let bar_y = card_y + 110.0 * scale;
                let bar_width = card_width - 44.0 * scale;
                draw_rectangle(
                    bar_x,
                    bar_y,
                    bar_width,
                    12.0 * scale,
                    Color::from_rgba(52, 64, 82, 255),
                );
                draw_rectangle(
                    bar_x,
                    bar_y,
                    bar_width * f32::from(battery.capacity) / 100.0,
                    12.0 * scale,
                    battery.state.color(),
                );
                draw_circle(
                    margin + 31.0 * scale,
                    card_y + 164.0 * scale,
                    6.0 * scale,
                    battery.state.color(),
                );
                draw_text_ex(
                    battery.state.label(),
                    margin + 47.0 * scale,
                    card_y + 170.0 * scale,
                    TextParams {
                        font_size: (17.0 * scale) as u16,
                        color: battery.state.color(),
                        ..Default::default()
                    },
                );
            }
            None => {
                draw_text_ex(
                    "Data baterai tidak tersedia",
                    margin + 22.0 * scale,
                    card_y + 85.0 * scale,
                    TextParams {
                        font_size: (19.0 * scale) as u16,
                        color: Color::from_rgba(255, 178, 76, 255),
                        ..Default::default()
                    },
                );
                draw_text_ex(
                    "Akses sysfs dibatasi perangkat.",
                    margin + 22.0 * scale,
                    card_y + 119.0 * scale,
                    TextParams {
                        font_size: (14.0 * scale) as u16,
                        color: Color::from_rgba(170, 180, 195, 255),
                        ..Default::default()
                    },
                );
            }
        }

        let advice_y = card_y + card_height + 28.0 * scale;
        draw_text_ex(
            "SARAN",
            margin,
            advice_y,
            TextParams {
                font_size: (13.0 * scale) as u16,
                color: Color::from_rgba(130, 170, 255, 255),
                ..Default::default()
            },
        );
        draw_text_ex(
            advice(reading),
            margin,
            advice_y + 31.0 * scale,
            TextParams {
                font_size: (16.0 * scale) as u16,
                color: Color::from_rgba(223, 229, 239, 255),
                ..Default::default()
            },
        );

        let note_y = advice_y + 116.0 * scale;
        draw_rectangle(
            margin,
            note_y,
            card_width,
            120.0 * scale,
            Color::from_rgba(35, 42, 56, 255),
        );
        draw_text_ex(
            "Catatan",
            margin + 16.0 * scale,
            note_y + 28.0 * scale,
            TextParams {
                font_size: (15.0 * scale) as u16,
                color: WHITE,
                ..Default::default()
            },
        );
        draw_text_ex(
            "Aplikasi tidak mengubah arus listrik atau",
            margin + 16.0 * scale,
            note_y + 55.0 * scale,
            TextParams {
                font_size: (13.0 * scale) as u16,
                color: Color::from_rgba(170, 180, 195, 255),
                ..Default::default()
            },
        );
        draw_text_ex(
            "mengaktifkan bypass charging.",
            margin + 16.0 * scale,
            note_y + 77.0 * scale,
            TextParams {
                font_size: (13.0 * scale) as u16,
                color: Color::from_rgba(170, 180, 195, 255),
                ..Default::default()
            },
        );
        draw_text_ex(
            "Daya masuk bergantung pada charger dan fitur perangkat.",
            margin,
            screen_height() - 24.0 * scale,
            TextParams {
                font_size: (11.0 * scale) as u16,
                color: Color::from_rgba(135, 147, 164, 255),
                ..Default::default()
            },
        );

        next_frame().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_only_valid_battery_percentages() {
        assert_eq!(parse_capacity(" 87\n"), Some(87));
        assert_eq!(parse_capacity("100"), Some(100));
        assert_eq!(parse_capacity("101"), None);
        assert_eq!(parse_capacity("-1"), None);
        assert_eq!(parse_capacity("unknown"), None);
    }

    #[test]
    fn maps_charge_states_without_assuming_unknown_is_charging() {
        assert_eq!(ChargeState::from_sysfs("Charging\n"), ChargeState::Charging);
        assert_eq!(
            ChargeState::from_sysfs("Not charging"),
            ChargeState::NotCharging
        );
        assert_eq!(ChargeState::from_sysfs("unavailable"), ChargeState::Unknown);
    }

    #[test]
    fn advice_does_not_claim_to_control_charging() {
        assert!(advice(None).contains("tidak menyediakan status"));
        assert!(advice(Some(BatteryReading {
            capacity: 45,
            state: ChargeState::Discharging,
        }))
        .contains("Baterai berkurang"));
    }
}
