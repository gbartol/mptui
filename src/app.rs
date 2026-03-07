use std::{array, error::Error, fs::{self, ReadDir}, os::unix::fs::FileExt, path::Path};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{
    DefaultTerminal, Frame, layout::{Constraint, Layout, Rect}, style::{Color, Style, Styled, Stylize}, text::{Line, Span}, widgets::{Block, List, ListItem, ListState, Paragraph}
};

use lofty::{file::AudioFile, probe::Probe};
use rodio::Player;

use crate::player;


/// The main application which holds the state and logic of the application.
#[derive(Debug, Default)]
pub struct Song {
    name: String,
    path: String,
    duration_sec: u64,
}

// #[derive(Debug, Default)]
pub struct App {
    songs_dir: String,
    songs: Vec<Song>,
    playing_song: Song,
    playing_duration_sec: usize,
    list_state: ListState,
    player: player::Audio,
    running: bool,
}

impl App {
    /// Construct a new instance of [`App`].
    pub fn new(args: &[String]) -> Result<Self, Box<dyn Error>> {
        if args.len() < 2 {
            return Err("not enough parameters.".into());
        }

        let songs_dir = args[1].clone();
        let songs = get_songs(Path::new(&songs_dir))?;

        let mut list_state = ListState::default();
        if !songs.is_empty() {
            list_state.select(Some(0));
        }

        let mut player = player::init();

        Ok(Self {
            songs_dir,
            songs,
            playing_song: Song::default(),
            playing_duration_sec: 0,
            list_state,
            player,
            running: true,
        })
    }

    /// Run the application's main loop.
    pub fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        self.running = true;
        while self.running {
            terminal.draw(|frame| self.render(frame))?;
            self.handle_crossterm_events()?;
        }
        Ok(())
    }

    /// Renders the user interface.
    ///
    /// This is where you add new widgets. See the following resources for more information:
    ///
    /// - <https://docs.rs/ratatui/latest/ratatui/widgets/index.html>
    /// - <https://github.com/ratatui/ratatui/tree/main/ratatui-widgets/examples>
    fn render(&mut self, frame: &mut Frame) {
        // ---- Layout
        use Constraint::{Length, Min};

        let vertical = Layout::vertical([Length(1), Min(0), Length(3)]);
        let [title_area, main_area, legend_area] = vertical.areas(frame.area());

        // ---- Title
        let title = Line::from("Music Player")
            .bold()
            .blue()
            .centered();
        frame.render_widget(
            Paragraph::new("")
                .block(Block::bordered().title(title))
                .centered(),
                title_area,
        );

        // ---- List of songs
        let items: Vec<ListItem> = self.songs
            .iter()
            .map(|song| {
                let content = format!(
                    "{} ({}:{:02})",
                    song.name, song.duration_sec / 60, song.duration_sec % 60
                );
                ListItem::new(content)
            })
            .collect();
        let songs_list = List::new(items)
            .block(Block::bordered().title("Songs"))
            .highlight_style(Style::new().reversed())
            .highlight_symbol(">> ");

        frame.render_stateful_widget(
            songs_list,
            main_area,
            &mut self.list_state,
        );

        // ---- Legend bar
        let legend_text = Paragraph::new(Line::from(vec![
            Span::styled("q", Style::new().fg(Color::Yellow)),
            Span::raw(": quit, "),
            Span::styled("j/k", Style::new().fg(Color::Yellow)),
            Span::raw(": navigate"),
        ]))
        .block(Block::bordered().title("Legend"));
        frame.render_widget(
            legend_text,
            legend_area,
        );


    }

    /// Reads the crossterm events and updates the state of [`App`].
    ///
    /// If your application needs to perform work in between handling events, you can use the
    /// [`event::poll`] function to check if there are any events available with a timeout.
    fn handle_crossterm_events(&mut self) -> color_eyre::Result<()> {
        match event::read()? {
            // it's important to check KeyEventKind::Press to avoid handling key release events
            Event::Key(key) if key.kind == KeyEventKind::Press => self.on_key_event(key),
            Event::Mouse(_) => {}
            Event::Resize(_, _) => {}
            _ => {}
        }
        Ok(())
    }

    /// Handles the key events and updates the state of [`App`].
    fn on_key_event(&mut self, key: KeyEvent) {
        match (key.modifiers, key.code) {
            (_, KeyCode::Esc | KeyCode::Char('q'))
            | (KeyModifiers::CONTROL, KeyCode::Char('c') | KeyCode::Char('C')) => self.quit(),
            // Add other key handlers here.
            (_, KeyCode::Char('j') | KeyCode::Down) => self.list_state.scroll_down_by(1),
            (_, KeyCode::Char('k') | KeyCode::Up) => self.list_state.scroll_up_by(1),
            (_, KeyCode::Enter) => self.play().expect("not able to play song."),
            _ => {}
        }
    }

    /// Set running to false to quit the application.
    fn quit(&mut self) {
        self.running = false;
    }
}

// Implementation of music player functions
impl App {

    fn refresh(&mut self) -> Result<(), Box<dyn Error>>{
        let songs = get_songs(Path::new(&self.songs_dir))?;

        Ok(())
    }

    fn play(&mut self) -> Result<(), Box<dyn Error>> {
        let selected_index = self.list_state.selected()
            .ok_or("not able to get selected index")?;
        let selected = self.songs.get(selected_index)
            .ok_or("not able to get selected")?;

        player::play(&mut self.player, &selected.path)?;

        Ok(())
    }

}

// ------- Pomoćne funkcije -----
impl App {

    fn render_message(&mut self, msg: &str, frame: &mut Frame, status_area: Rect) {
        frame.render_widget(
            Block::bordered().title(msg),
            status_area,
        );
    }

}

fn get_songs(songs_dir: &Path) -> Result<Vec<Song>, Box<dyn Error>> {

    let dir_contents= fs::read_dir(songs_dir)?;


    let mut songs = Vec::new();
    for file in dir_contents {
        let file = file?;
        let path = file.path();

        // provjera ekstenzije
        if !path.is_dir() && path.extension()
                .map(|s| s == "mp3" || s == "flac" || s == "wav")
                .unwrap_or(false) {

            if let Some(path_str) = path.to_str() {
                // duration
                let metadata = Probe::open(path_str)?.read()?;
                let duration_sec = metadata.properties().duration().as_secs();
                let song_name = file
                    .file_name()
                    .into_string()
                    .unwrap_or("--".to_string());

                songs.push(Song {
                    name: song_name,
                    path: path_str.to_string(),
                    duration_sec,
                });
            }
        }
    }

    Ok(songs)
}
