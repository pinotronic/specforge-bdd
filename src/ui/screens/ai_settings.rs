use iced::{
    Background, Border, Element, Length,
    widget::{button, column, container, pick_list, row, text, text_input},
};

use crate::ui::{
    components::help_panel::help_panel,
    message::{AiProviderType, Message},
    theme::{CONTENT_BG, ERROR_COLOR, HINT_COLOR, MUTED_COLOR, SUCCESS_COLOR},
};

#[allow(clippy::too_many_arguments)]
pub fn ai_settings_screen<'a>(
    provider: &'a AiProviderType,
    api_key_draft: &'a str,
    claude_model_draft: &'a str,
    ollama_url_draft: &'a str,
    ollama_model_draft: &'a str,
    minimax_api_key_draft: &'a str,
    minimax_model_draft: &'a str,
    is_configured: bool,
    ai_error: Option<&'a str>,
) -> Element<'a, Message> {
    let heading = text("⚙ Ajustes IA").size(22);

    let guide = help_panel(
        "Proveedores de IA disponibles",
        &[
            "Claude — API de Anthropic. Obtén tu clave en console.anthropic.com.",
            "MiniMax — Alternativa económica. API key en platform.minimaxi.com.",
            "Ollama — IA local sin costo. Requiere Ollama corriendo en localhost:11434.",
            "La clave API solo se guarda en memoria y se pierde al cerrar la aplicación.",
            "Sin proveedor configurado, los botones ✨ aparecen pero no realizan llamadas.",
        ],
    );

    let description = text(
        "Configura el proveedor de inteligencia artificial. \
La clave API solo se guarda en memoria durante la sesión.",
    )
    .size(13)
    .color(MUTED_COLOR);

    // ── provider selector ─────────────────────────────────────────────────
    let providers = vec![
        AiProviderType::None,
        AiProviderType::Claude,
        AiProviderType::MiniMax,
        AiProviderType::Ollama,
    ];
    let provider_row = row![
        text("Proveedor:").size(14).width(120),
        pick_list(providers, Some(provider.clone()), Message::AiSelectProvider).padding([7, 10]),
    ]
    .spacing(12)
    .align_y(iced::Alignment::Center);

    // ── Claude fields ─────────────────────────────────────────────────────
    let claude_section: Element<'a, Message> = if *provider == AiProviderType::Claude {
        column![
            text("Claude API").size(15).color(HINT_COLOR),
            row![
                text("API Key *").size(13).width(120),
                text_input("sk-ant-…", api_key_draft)
                    .on_input(Message::AiApiKeyChanged)
                    .padding([7, 10])
                    .size(14)
                    .width(Length::Fill),
            ]
            .spacing(12)
            .align_y(iced::Alignment::Center),
            row![
                text("Modelo").size(13).width(120),
                text_input("claude-haiku-4-5-20251001", claude_model_draft)
                    .on_input(Message::AiClaudeModelChanged)
                    .padding([7, 10])
                    .size(14)
                    .width(Length::Fill),
            ]
            .spacing(12)
            .align_y(iced::Alignment::Center),
            text("Modelos sugeridos: claude-haiku-4-5-20251001 (rápido) · claude-sonnet-4-6 (mejor calidad)")
                .size(11)
                .color(MUTED_COLOR),
        ]
        .spacing(10)
        .into()
    } else {
        text("").size(1).into()
    };

    // ── MiniMax fields ────────────────────────────────────────────────────
    let minimax_section: Element<'a, Message> = if *provider == AiProviderType::MiniMax {
        column![
            text("MiniMax M3").size(15).color(HINT_COLOR),
            row![
                text("API Key *").size(13).width(120),
                text_input("eyJ…", minimax_api_key_draft)
                    .on_input(Message::AiMinimaxApiKeyChanged)
                    .padding([7, 10])
                    .size(14)
                    .width(Length::Fill),
            ]
            .spacing(12)
            .align_y(iced::Alignment::Center),
            row![
                text("Modelo").size(13).width(120),
                text_input("MiniMax-M3", minimax_model_draft)
                    .on_input(Message::AiMinimaxModelChanged)
                    .padding([7, 10])
                    .size(14)
                    .width(Length::Fill),
            ]
            .spacing(12)
            .align_y(iced::Alignment::Center),
            text(
                "Endpoint: api.minimax.chat/v1/chat/completions  \
Obtén tu API key en platform.minimaxi.com"
            )
            .size(11)
            .color(MUTED_COLOR),
        ]
        .spacing(10)
        .into()
    } else {
        text("").size(1).into()
    };

    // ── Ollama fields ─────────────────────────────────────────────────────
    let ollama_section: Element<'a, Message> = if *provider == AiProviderType::Ollama {
        column![
            text("Ollama (local)").size(15).color(HINT_COLOR),
            row![
                text("URL").size(13).width(120),
                text_input("http://localhost:11434", ollama_url_draft)
                    .on_input(Message::AiOllamaUrlChanged)
                    .padding([7, 10])
                    .size(14)
                    .width(Length::Fill),
            ]
            .spacing(12)
            .align_y(iced::Alignment::Center),
            row![
                text("Modelo").size(13).width(120),
                text_input("llama3.2", ollama_model_draft)
                    .on_input(Message::AiOllamaModelChanged)
                    .padding([7, 10])
                    .size(14)
                    .width(Length::Fill),
            ]
            .spacing(12)
            .align_y(iced::Alignment::Center),
            text("Asegúrate de que Ollama esté corriendo y el modelo esté descargado.")
                .size(11)
                .color(MUTED_COLOR),
        ]
        .spacing(10)
        .into()
    } else {
        text("").size(1).into()
    };

    // ── save button ───────────────────────────────────────────────────────
    let save_btn = {
        let b = button(text("Guardar y conectar").size(14)).padding([8, 20]);
        if *provider != AiProviderType::None {
            b.on_press(Message::AiSaveConfig)
        } else {
            b
        }
    };

    // ── status ────────────────────────────────────────────────────────────
    let status: Element<'a, Message> = if let Some(err) = ai_error {
        text(format!("✗ {err}")).size(13).color(ERROR_COLOR).into()
    } else if is_configured {
        text("✓ Proveedor configurado y listo.")
            .size(13)
            .color(SUCCESS_COLOR)
            .into()
    } else {
        text("○ Sin proveedor configurado. Las funciones IA estarán deshabilitadas.")
            .size(13)
            .color(MUTED_COLOR)
            .into()
    };

    let content = column![
        heading,
        guide,
        description,
        provider_row,
        claude_section,
        minimax_section,
        ollama_section,
        save_btn,
        status,
    ]
    .spacing(20)
    .padding(32)
    .max_width(600);

    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_| iced::widget::container::Style {
            background: Some(Background::Color(CONTENT_BG)),
            border: Border::default(),
            ..Default::default()
        })
        .into()
}
