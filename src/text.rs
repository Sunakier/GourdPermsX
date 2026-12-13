use pumpkin_plugin_api::TextComponent;

/// Keep the configured &#RRGGBB syntax while using Pumpkin's legacy text parser.
pub fn parse_message(input: &str) -> TextComponent {
    TextComponent::from_legacy_string_with_code(&legacy_codes(input), CODE)
}

// A separate marker lets literal ampersands pass through the host parser intact.
const CODE: char = '\0';

fn legacy_codes(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '&' {
            output.push(if ch == CODE {
                char::REPLACEMENT_CHARACTER
            } else {
                ch
            });
            continue;
        }
        match chars.peek().copied().map(|c| c.to_ascii_lowercase()) {
            Some('#')
                if chars
                    .clone()
                    .skip(1)
                    .take_while(|c| c.is_ascii_hexdigit())
                    .take(6)
                    .count()
                    == 6 =>
            {
                chars.next();
                output.push(CODE);
                output.push('x');
                for digit in chars.by_ref().take(6) {
                    output.push(CODE);
                    output.push(digit);
                }
            }
            Some('0'..='9' | 'a'..='f' | 'k'..='o' | 'r') => output.push(CODE),
            _ => output.push('&'),
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::legacy_codes;

    #[test]
    fn preserves_literal_ampersands_and_converts_only_complete_colour_codes() {
        assert_eq!(
            legacy_codes("R&D & &#fc0a6f玩家&r &#fcb中文&").replace('\0', "§"),
            "R§D & §x§f§c§0§a§6§f玩家§r &#fcb中文&"
        );
    }
}
