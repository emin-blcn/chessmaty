use std::fs;
use std::{sync::Mutex, path::PathBuf};
use std::process::{Child, ChildStdout, ChildStdin, Command, Stdio};
use std::io::{BufReader, BufRead, Write};
use shakmaty::Move;
use shakmaty::uci::UciMove;
use godot::{classes::Os, obj::Singleton, global::godot_error, global::godot_warn};
use godot::classes::class_macros::private::virtuals::ZipReader::GodotStringExt;
use crate::enums::GameMode;


const THINKING_TIME_MS: u16 = 1000; // AI thinking time in not-timed game


pub struct ChessAI
{
    process: Child,
    // using Mutex, because godot-rust locks the whole object while a "&mut self" method runs, other threads can't call methods at this time,
    reader_mutex: Mutex<BufReader<ChildStdout>>,
    writer_mutex: Mutex<ChildStdin>,
    stop_ai_thinking_mutex: Mutex<bool>,
    move_history: Vec<UciMove>,
    game_mode: GameMode,
    fen_string: String,
    is_timed_game: bool,
    time_increment: i64
}


impl ChessAI
{
    pub fn new(game_mode: GameMode, fen_string: String, ai_skill_level: i64, time_per_side: i64, time_increment: i64) -> Self
    {
        let exist_engine_file_path = Self::verify_engine_file();
        let mut child_process = Command::new(exist_engine_file_path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn().unwrap();
        let mut reader = BufReader::new(child_process.stdout.take().unwrap());
        let mut writer = child_process.stdin.take().unwrap();

        writer.write_all("uci\n".as_bytes()).unwrap();
        let _ = writer.flush();

        let mut line = String::new();
        loop
        {
            line.clear();
            reader.read_line(&mut line).unwrap();

            if line.trim() == "uciok"
            {
                break;
            }
        }

        writer.write_all(
            format!(
                "setoption name UCI_Variant value {}\n",
                match game_mode {
                    GameMode::Standard | GameMode::Chess960 => "chess",
                    GameMode::KingOfTheHill => "kingofthehill",
                    GameMode::ThreeCheck => "3check",
                    GameMode::CrazyHouse => "crazyhouse",
                    GameMode::Antichess => "antichess",
                    GameMode::Atomic => "atomic",
                    GameMode::Horde => "horde",
                    GameMode::RacingKings =>  "racingkings"
                }
            ).as_bytes()
        ).unwrap();
        writer.write_all("setoption name UCI_Chess960 value true\n".as_bytes()).unwrap();
        writer.write_all(format!("setoption name Skill Level value {}\n", ai_skill_level).as_bytes()).unwrap();
        writer.write_all("ucinewgame\n".as_bytes()).unwrap();
        writer.write_all("isready\n".as_bytes()).unwrap();
        let _ = writer.flush();

        loop
        {
            line.clear();
            reader.read_line(&mut line).unwrap();

            if line.trim() == "readyok"
            {
                break;
            }
        }

        // A piece of wood is more valuable than all the gold in the world,
        // because gold can be found everywhere in the universe but trees exist only here.

        Self {
            process: child_process,
            reader_mutex: Mutex::<BufReader<ChildStdout>>::new(reader),
            writer_mutex: Mutex::<ChildStdin>::new(writer),
            stop_ai_thinking_mutex: Mutex::<bool>::new(false),
            move_history: Vec::<UciMove>::new(),
            game_mode,
            fen_string,
            is_timed_game: time_per_side != -9999, // no time limit if time_per_side value is -9999 ms
            time_increment
        }
    }


    fn verify_engine_file() -> PathBuf
    {
        #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
        mod engine_file
        {
            pub const BMI2_NAME: &str = "fairy-stockfish_x86-64-bmi2";
            pub const BMI2_BYTES: &[u8] = include_bytes!("../../bin/fairy-stockfish_x86-64-bmi2");

            pub const MODERN_NAME: &str = "fairy-stockfish_x86-64-modern";
            pub const MODERN_BYTES: &[u8] = include_bytes!("../../bin/fairy-stockfish_x86-64-modern");

            pub const X86_64_NAME: &str = "fairy-stockfish_x86-64";
            pub const X86_64_BYTES: &[u8] = include_bytes!("../../bin/fairy-stockfish_x86-64");
        }
        #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
        mod engine_file
        {
            pub const BMI2_NAME: &str = "fairy-stockfish_x86-64-bmi2.exe";
            pub const BMI2_BYTES: &[u8] = include_bytes!("../../bin/fairy-stockfish_x86-64-bmi2.exe");

            pub const MODERN_NAME: &str = "fairy-stockfish_x86-64-modern.exe";
            pub const MODERN_BYTES: &[u8] = include_bytes!("../../bin/fairy-stockfish_x86-64-modern.exe");

            pub const X86_64_NAME: &str = "fairy-stockfish_x86-64.exe";
            pub const X86_64_BYTES: &[u8] = include_bytes!("../../bin/fairy-stockfish_x86-64.exe");
        }
        // A vine rising by clinging to a great tree.
        let (engine_file_name, engine_file_bytes) = {
            let modern_features = is_x86_feature_detected!("sse4.1") && is_x86_feature_detected!("popcnt");
            // see https://github.com/fairy-stockfish/Fairy-Stockfish/blob/4e3d0147d5b8da1b780a29f0b3e1d24311d028fa/src/Makefile#L185
            let bmi2_features = is_x86_feature_detected!("bmi2") && is_x86_feature_detected!("avx2") && modern_features;
            // see https://github.com/fairy-stockfish/Fairy-Stockfish/blob/4e3d0147d5b8da1b780a29f0b3e1d24311d028fa/src/Makefile#L202
            if bmi2_features {
                (engine_file::BMI2_NAME, engine_file::BMI2_BYTES)
            }
            else if modern_features {
                (engine_file::MODERN_NAME, engine_file::MODERN_BYTES)
            }
            else {
                (engine_file::X86_64_NAME, engine_file::X86_64_BYTES)
            }
        };
        let exist_engine_file_path_string = Os::singleton().get_user_data_dir().path_join(&engine_file_name.to_gstring()).to_string();
        let exist_engine_file_path = PathBuf::from(exist_engine_file_path_string);
        let is_engine_file_exist: bool;

        if !exist_engine_file_path.exists()
        {
            is_engine_file_exist = false;
        }
        else
        {
            match fs::read(&exist_engine_file_path)
            {
                Err(err) =>
                {
                    is_engine_file_exist = false;
                    godot_warn!("[{}:{}] {}", file!(), line!(), err);
                }
                Ok(exist_engine_file_bytes) =>
                {
                    // skip xxh3 hash verification and make false "is_engine_file_exist" variable if file sizes don't match
                    if engine_file_bytes.len() != exist_engine_file_bytes.len()
                    {
                        is_engine_file_exist = false;
                    }
                    else
                    {
                        use xxhash_rust::xxh3::xxh3_64;

                        let engine_file_hash = xxh3_64(engine_file_bytes);
                        let exist_engine_file_hash = xxh3_64(exist_engine_file_bytes.as_slice());

                        is_engine_file_exist = engine_file_hash == exist_engine_file_hash;
                    }
                }
            }
        }

        // create/write file if broken or not exist
        if !is_engine_file_exist
        {
            if let Err(err) = fs::write(&exist_engine_file_path, engine_file_bytes)
            {// writing failed
                godot_error!("[{}:{}] {}.", file!(), line!(), err);
                return PathBuf::new();
            }
        }

        // execute permission required in Unix systems (linux, Mac)
        #[cfg(target_family = "unix")]
        {
            use std::os::unix::fs::PermissionsExt;

            if let Ok(file_metadata) = fs::metadata(&exist_engine_file_path)
            {
                let mut file_permissions = file_metadata.permissions();
                if (file_permissions.mode() & 0o777) != 0o755
                {
                    file_permissions.set_mode(0o755); // Owner: 7 (rwx), Group: 5 (r-x), Others: 5 (r-x)
                    if let Err(err) = fs::set_permissions(&exist_engine_file_path, file_permissions)
                    {
                        godot_error!("[{}:{}] {}.", file!(), line!(), err);
                    }
                }
            }
        }

        exist_engine_file_path
    }
    // If the first one goes badly, you wants a second chance, but what if the second one goes badly too?
    // I don't want second.
    pub fn best_move(&self, white_time_left_ms: i64, black_time_left_ms: i64) -> String
    {
        let mut uci_moves_string = String::new();
        for uci_move in &self.move_history
        {
            uci_moves_string.push_str(&uci_move.to_string());
            uci_moves_string.push(' ');
        }

        {
            let mut writer_mutex_guard = self.writer_mutex.lock().unwrap();

            // give begin board fen to AI if game mode is Chess960, else give standard start position
            if self.game_mode == GameMode::Chess960
            {
                if self.move_history.is_empty()
                {// move list is empty, AI will make first move
                    (*writer_mutex_guard).write_all(format!("position fen {}\n", self.fen_string).as_bytes()).unwrap();
                }
                else
                {// move list is not empty, AI will make next move
                    (*writer_mutex_guard).write_all(
                        format!(
                            "position fen {} moves {}\n",
                            self.fen_string,
                            uci_moves_string
                        ).as_bytes()
                    ).unwrap();
                }
            }
            else
            {
                if self.move_history.is_empty()
                {// move list is empty, AI will make first move
                    (*writer_mutex_guard).write_all("position startpos\n".as_bytes()).unwrap();
                }
                else
                {// move list is not empty, AI will make next move
                    (*writer_mutex_guard).write_all(format!("position startpos moves {}\n", uci_moves_string).as_bytes()).unwrap();
                }
            }
            let _ = (*writer_mutex_guard).flush();

            if self.is_timed_game
            {
                (*writer_mutex_guard).write_all(
                    format!(
                        "go wtime {} btime {} winc {} binc {}\n",
                        white_time_left_ms,
                        black_time_left_ms,
                        self.time_increment,
                        self.time_increment
                    ).as_bytes()
                ).unwrap();
            }
            else
            {
                (*writer_mutex_guard).write_all(format!("go movetime {}\n", THINKING_TIME_MS).as_bytes()).unwrap();
            }
            let _ = (*writer_mutex_guard).flush();
        }
        // I don’t have enough strength for second step.
        let mut reader_mutex_guard = self.reader_mutex.lock().unwrap();
        let mut best_move = String::new();
        let mut line = String::new();
        loop
        {
            line.clear();
            match (*reader_mutex_guard).read_line(&mut line)
            {
                Ok(0) => break,
                Ok(_) =>
                {
                    if line.starts_with("bestmove") // e.g. "bestmove e2e4 ponder e7e5"
                    {
                        {
                            let mut stop_ai_thinking_mutex_guard = self.stop_ai_thinking_mutex.lock().unwrap();
                            if *stop_ai_thinking_mutex_guard
                            {
                                *stop_ai_thinking_mutex_guard = false;
                                break;
                            }
                        }

                        let mut words_iter = line.split_whitespace(); // like ["bestmove", "e2e4", "ponder", "e7e5"]
                        words_iter.next(); // skip "bestmove" element
                        if let Some(best_move_str) = words_iter.next() // get "e2e4" element
                        {
                            best_move = best_move_str.to_string();
                        }
                        break;
                    }
                }
                Err(_) =>
                {// Good or bad, handsome or ugly, rich or poor, they are all equal now.
                    break;
                }
            }
        }
        best_move
    }


    pub fn move_history_add_new(&mut self, new_move: Move)
    {
        self.move_history.push(
            UciMove::from_move(
            new_move,
            shakmaty::CastlingMode::Chess960
            )
        );
    }


    pub fn move_history_remove_last(&mut self)
    {
        let _ = self.move_history.pop();
    }


    pub fn stop_ai_thinking(&self)
    {
        let mut stop_ai_thinking_mutex_guard = self.stop_ai_thinking_mutex.lock().unwrap();
        *stop_ai_thinking_mutex_guard = true;
        // It can't be real, it must be a dream or a nightmare.
        let mut writer_mutex_guard = self.writer_mutex.lock().unwrap();
        (*writer_mutex_guard).write_all("stop\n".as_bytes()).unwrap();
        let _ = (*writer_mutex_guard).flush();
    }
}


impl Drop for ChessAI
{
    // Don't be sad anymore, it's almost over.
    fn drop(&mut self)
    {
        if let Ok(mut writer_mutex_guard) = self.writer_mutex.lock()
        {
            (*writer_mutex_guard).write_all("quit\n".as_bytes()).unwrap();
            let _ = (*writer_mutex_guard).flush();
        }

        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}
