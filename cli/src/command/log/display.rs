use std::{fmt::Display, time::Duration};

use chrono::{DateTime, Local};
use lapse::{log::ResponseLog, section::Section};

use colored::{Color, Colorize as _};

pub struct DetailedLogEntry(pub ResponseLog);
pub struct InlineLogEntry(pub ResponseLog);

fn status_color(status: u16) -> colored::Color {
  match status {
    200 | 201 | 204 => Color::Green,
    500 | 503 | 400 | 404 | 403 | 401 => Color::Red,
    _ => Color::Blue,
  }
}
pub fn method_color(method: &str) -> colored::Color {
  match method {
    "GET" => Color::Green,
    "DELETE" => Color::Red,
    "POST" => Color::Blue,
    "MULTIPART" => Color::Blue,
    "PATCH" => Color::Yellow,
    "PUT" => Color::Yellow,
    _ => Color::White,
  }
}

pub struct InlineDisplaySection<'a>(pub &'a Section);

impl<'a> Display for InlineDisplaySection<'a> {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match &self.0 {
      Section::Http(http_request) => {
        let method = &http_request.method;
        write!(
          f,
          "{} {}",
          method.color(method_color(method)),
          http_request.url.black()
        )?;
      }
      Section::Multipart(multipart_request) => {
        write!(f, "{} {}", "MULTIPART".blue(), multipart_request.url)?;
      }
      Section::GraphQL(graphql_request) => {
        write!(f, "{} {}", "GRAPHQL".bright_red(), graphql_request.url)?;
      }
      Section::Doc(_) => write!(f, "{}", "Doc".bright_blue())?,
      Section::Empty => write!(f, "{}", "Empty section".black())?,
    }

    Ok(())
  }
}

impl Display for InlineLogEntry {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let section = &self.0.result.section;
    let inline_section_representation = InlineDisplaySection(section);

    let curr_time = Local::now();
    let dt = DateTime::from_timestamp_nanos(self.0.result.timestamp as i64)
      .with_timezone(&curr_time.timezone());
    let formated_date = dt.format("%d-%m-%Y %H:%M:%S").to_string();
    write!(
      f,
      "{} {}",
      formated_date.black(),
      inline_section_representation
    )?;

    Ok(())
  }
}

impl Display for DetailedLogEntry {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let request = &self.0.request;
    writeln!(f, "{} {}", "Request".black(), request.green())?;

    let curr_time = Local::now();
    let curr_timezone = curr_time.timezone();

    let dt =
      DateTime::from_timestamp_nanos(self.0.result.timestamp as i64).with_timezone(&curr_timezone);
    let formated_date = dt.format("%d-%m-%Y %H:%M:%S").to_string();
    writeln!(f, "{} {}", "Date:".black(), formated_date.cyan())?;

    let base_duration = Duration::from_nanos_u128(self.0.result.duration);
    let duration_milis = base_duration.as_millis();
    writeln!(
      f,
      "{} {}{}",
      "Duration:".black(),
      duration_milis.to_string().purple(),
      "ms".purple()
    )?;
    writeln!(
      f,
      "{} {}\n",
      "Status:".black(),
      self
        .0
        .result
        .status
        .to_string()
        .color(status_color(self.0.result.status))
    )?;

    writeln!(f, "{}\n", "Headers".red())?;

    for header in self.0.result.headers.iter() {
      writeln!(
        f,
        "{}: {}",
        header.name.bright_black(),
        header.value.yellow()
      )?;
    }

    writeln!(f)?;
    writeln!(f, "{}", self.0.result.text)?;

    Ok(())
  }
}
