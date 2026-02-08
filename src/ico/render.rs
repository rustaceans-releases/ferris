use crate::ico::icon::ICON;
use colored::Colorize;

pub fn render(art: bool, info: &[String]) {
    if art {
        let art_width = ICON[0].len();
        let art_len = ICON.len();
        let info_len = info.len();
        let max_lines = art_len.max(info_len);
        for i in 0..max_lines {
            let art_line = if i < art_len {
                ICON[i].bright_red().to_string()
            } else {
                " ".repeat(art_width)
            };
            let info_line = if i < info_len {
                info[i].clone()
            } else {
                "".into()
            };
            println!("{:<width$}  {}", art_line, info_line, width = art_width);
        }
    } else {
        for line in info {
            println!("{}", line);
        }
    }
}