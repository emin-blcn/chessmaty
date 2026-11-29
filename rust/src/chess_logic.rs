use shakmaty::{uci::UciMove, fen::Fen, zobrist::Zobrist64};
use shakmaty::{CastlingMode, Color, EnPassantMode, Move, Position, Role, Square, Outcome};
use shakmaty::variant::{VariantPosition, Chess, KingOfTheHill, ThreeCheck, Crazyhouse, Antichess, Atomic, Horde, RacingKings};
use godot::{prelude::*, global::randi_range};
use godot::classes::{RefCounted, IRefCounted};
use crate::enums;
use crate::chess_ai::ChessAI;


#[derive(GodotClass)]
#[class(base=RefCounted)]
struct ChessLogic
{
    base: Base<RefCounted>,
    player_color: enums::ChessColor,
    game_mode: enums::GameMode,
    position: VariantPosition,
    position_history: Vec<VariantPosition>,
    position_hash_history: Vec<u64>,
    chess_ai: Option<ChessAI>
}


#[godot_api]
impl IRefCounted for ChessLogic
{
    fn init(base: Base<RefCounted>) -> Self
    {
        Self
        {
            base,
            player_color: enums::ChessColor::White,
            game_mode: enums::GameMode::Standard,
            position: VariantPosition::default(),
            position_history: Vec::<VariantPosition>::new(),
            position_hash_history: Vec::<u64>::new(),
            chess_ai: None
        }
    }
}


#[godot_api]
impl ChessLogic
{
    #[signal]
    fn move_applied(move_type: GString, from: GString, to: GString);
    #[signal]
    fn promotion_piece_updated(from: GString, to: GString, role: enums::PieceRole);
    #[signal]
    fn promotion_move_played_by_ai(from: GString, to: GString, role: enums::PieceRole);
    #[signal]
    fn put_move_applied(role: enums::PieceRole, to: GString);
    #[signal]
    fn undo_last_move_applied(double_undo: bool);


    #[func]
    fn setup(&mut self, data: Dictionary<GString, Variant>)
    {
        let player_color = data.get("player_color").unwrap().to::<enums::ChessColor>();
        let game_mode = data.get("game_mode").unwrap().to::<enums::GameMode>();
        let connection_type = data.get("connection_type").unwrap().to::<enums::ConnectionType>();
        let mut chess960_fen = data.get("chess960_fen").unwrap().to::<String>();
        if chess960_fen != "-"
        {
            chess960_fen.push_str(" w KQkq - 0 1");
        }

        self.player_color = player_color;
        self.game_mode = game_mode;

        match connection_type
        {
            enums::ConnectionType::Local =>
            {
                self.position = match game_mode {
                    enums::GameMode::Standard => VariantPosition::Chess(Chess::default()),
                    enums::GameMode::Chess960 => {
                        let fen = Fen::from_ascii(chess960_fen.as_bytes()).unwrap();
                        VariantPosition::Chess(fen.into_position(CastlingMode::Chess960).unwrap())
                    }
                    enums::GameMode::KingOfTheHill => VariantPosition::KingOfTheHill(KingOfTheHill::default()),
                    enums::GameMode::ThreeCheck => VariantPosition::ThreeCheck(ThreeCheck::default()),
                    enums::GameMode::CrazyHouse => VariantPosition::Crazyhouse(Crazyhouse::default()),
                    enums::GameMode::Antichess => VariantPosition::Antichess(Antichess::default()),
                    enums::GameMode::Atomic => VariantPosition::Atomic(Atomic::default()),
                    enums::GameMode::Horde => VariantPosition::Horde(Horde::default()),
                    enums::GameMode::RacingKings => VariantPosition::RacingKings(RacingKings::default()),
                };

                let local_opponent = data.get("local_opponent").unwrap().to::<enums::LocalOpponent>();
                // It is sad to know, and even sadder to know that it will not change.
                if local_opponent == enums::LocalOpponent::AI
                {
                    let ai_skill_level = data.get("ai_skill_level").unwrap().to::<i64>();
                    let time_per_side = data.get("time_per_side").unwrap().to::<i64>();
                    let time_increment = data.get("time_increment").unwrap().to::<i64>();
                    self.chess_ai = Some(ChessAI::new(game_mode, chess960_fen, ai_skill_level, time_per_side, time_increment));
                }
            }
            enums::ConnectionType::Lan =>
            {
                self.position = match game_mode {
                    enums::GameMode::Standard => VariantPosition::Chess(Chess::default()),
                    enums::GameMode::Chess960 => {
                        let fen = Fen::from_ascii(chess960_fen.as_bytes()).unwrap();
                        VariantPosition::Chess(fen.into_position(CastlingMode::Chess960).unwrap())
                    }
                    enums::GameMode::KingOfTheHill => VariantPosition::KingOfTheHill(KingOfTheHill::default()),
                    enums::GameMode::ThreeCheck => VariantPosition::ThreeCheck(ThreeCheck::default()),
                    enums::GameMode::CrazyHouse => VariantPosition::Crazyhouse(Crazyhouse::default()),
                    enums::GameMode::Antichess => VariantPosition::Antichess(Antichess::default()),
                    enums::GameMode::Atomic => VariantPosition::Atomic(Atomic::default()),
                    enums::GameMode::Horde => VariantPosition::Horde(Horde::default()),
                    enums::GameMode::RacingKings => VariantPosition::RacingKings(RacingKings::default()),
                };
            }
        }

        // add first opening board hash
        self.position_hash_history.push(
            self.position.zobrist_hash::<Zobrist64>(EnPassantMode::Legal).0
        );
    }


    #[func]
    fn random_chess960_fen() -> GString
    {
        const ALL_FENS_STR: &str = include_str!("chess960_fens.txt");
        let all_fens_vector: Vec<&str> = ALL_FENS_STR.lines().collect();
        let random_number = randi_range(0, 960 - 1) as usize;
        // Nothing changes. The only thing that changes is that some people realize this.
        format!("{}/pppppppp/8/8/8/8/PPPPPPPP/{}", all_fens_vector[random_number], all_fens_vector[random_number].to_uppercase()).to_gstring()
    }


    #[func]
    fn active_board_fen_64_char(&self) -> GString
    {
        // piece chars are same and empty squares are " " (space). Always 64 char length
        let fen_string = self.position.board().board_fen().to_string();
        let mut fen_string_64_char = String::with_capacity(64);

        for chr in fen_string.chars()
        {
            match chr
            {
                '/' => continue,
                '1' => fen_string_64_char.push_str(" "),
                '2' => fen_string_64_char.push_str("  "),
                '3' => fen_string_64_char.push_str("   "),
                '4' => fen_string_64_char.push_str("    "),
                '5' => fen_string_64_char.push_str("     "),
                '6' => fen_string_64_char.push_str("      "),
                '7' => fen_string_64_char.push_str("       "),
                '8' => fen_string_64_char.push_str("        "),
                _ => fen_string_64_char.push(chr)
            }
        }
        fen_string_64_char.to_gstring()
    }


    #[func]
    fn piece_role_from_square(&self, square: String) -> enums::PieceRole
    {
        let square = Square::from_ascii(square.as_bytes()).unwrap();

        match self.position.board().piece_at(square)
        {
            Some(piece) =>
            {
                match piece.role
                {
                    Role::King => enums::PieceRole::King,
                    Role::Queen => enums::PieceRole::Queen,
                    Role::Rook => enums::PieceRole::Rook,
                    Role::Bishop => enums::PieceRole::Bishop,
                    Role::Knight => enums::PieceRole::Knight,
                    Role::Pawn => enums::PieceRole::Pawn
                }
            }
            None => enums::PieceRole::Empty
        }
    }


    #[func]
    fn piece_role_from_square_in_put_move(&self, square: String) -> enums::PieceRole
    {
        let square = Square::from_ascii(square.as_bytes()).unwrap();
        match self.position.board().piece_at(square)
        {
            None => enums::PieceRole::Empty,
            Some(piece) =>
            {
                if self.game_mode == enums::GameMode::CrazyHouse && self.position.promoted().contains(square)
                {
                    enums::PieceRole::Pawn
                }
                else
                {
                    match piece.role
                    {
                        Role::King => enums::PieceRole::King,
                        Role::Queen => enums::PieceRole::Queen,
                        Role::Rook => enums::PieceRole::Rook,
                        Role::Bishop => enums::PieceRole::Bishop,
                        Role::Knight => enums::PieceRole::Knight,
                        Role::Pawn => enums::PieceRole::Pawn
                    }
                }
            }
        }
    }


    #[func]
    fn piece_color_from_square(&self, square: String) -> enums::ChessColor
    {
        let square = Square::from_ascii(square.as_bytes()).unwrap();

        match self.position.board().piece_at(square)
        {
            Some(piece) =>
            {
                match piece.color
                {
                    Color::White => enums::ChessColor::White,
                    Color::Black => enums::ChessColor::Black
                }
            }
            _ => panic!()
        }
    }


    #[func]
    fn active_turn(&self) -> enums::ChessColor
    {
        match self.position.turn()
        {
            Color::White => enums::ChessColor::White,
            Color::Black => enums::ChessColor::Black
        }
    }


    #[func]
    fn crazyhouse_pockets(&self) -> Array<Vector3i> // x = color, y = role, z = count value
    {
        let pockets = self.position.pockets().unwrap();
        let mut pockets_for_godot = Array::<Vector3i>::new();

        for color in [enums::ChessColor::White, enums::ChessColor::Black]
        {
            for role in [enums::PieceRole::Queen, enums::PieceRole::Rook, enums::PieceRole::Bishop, enums::PieceRole::Knight, enums::PieceRole::Pawn]
            {
                let shakmaty_color = match color {
                    enums::ChessColor::White => Color::White,
                    enums::ChessColor::Black => Color::Black
                };
                let shakmaty_role = match role {
                    enums::PieceRole::Queen => Role::Queen,
                    enums::PieceRole::Rook => Role::Rook,
                    enums::PieceRole::Bishop => Role::Bishop,
                    enums::PieceRole::Knight => Role::Knight,
                    enums::PieceRole::Pawn => Role::Pawn,
                    _ => Role::Queen
                };

                pockets_for_godot.push(
                    Vector3i::new(
                        color as i32,
                        role as i32,
                        pockets[shakmaty_color][shakmaty_role] as i32
                    )
                );
            }
        }

        pockets_for_godot
    }


    #[func]
    fn legal_moves_from_square(&self, from: GString) -> Dictionary<GString, enums::MoveType>
    {
        let mut legal_moves_for_godot = Dictionary::<GString, enums::MoveType>::new();
        let from = Square::from_ascii(from.to_string().as_bytes()).unwrap();
        // Being happy is a need only for those who are alive.
        for legal_move in self.position.legal_moves()
        {
            if legal_move.is_put()
            {
                continue;
            }
            else if legal_move.from().unwrap() == from
            {// shakmaty legal move from square == selected square from Godot, add move to Godot legal move list
                let to = legal_move.to();
                let to_as_gstring = to.to_string().to_gstring();
                if !legal_moves_for_godot.contains_key(&to_as_gstring)
                {
                    match legal_move
                    {
                        Move::Normal {..} =>
                        {
                            if legal_move.is_promotion()
                            {
                                legal_moves_for_godot.set(&to_as_gstring, enums::MoveType::Promotion);
                            }
                            else
                            {
                                legal_moves_for_godot.set(&to_as_gstring, enums::MoveType::Normal);
                            }
                        }
                        Move::EnPassant {..} =>
                        {
                            legal_moves_for_godot.set(&to_as_gstring, enums::MoveType::EnPassant);
                        }
                        Move::Castle{..} =>
                        {
                            legal_moves_for_godot.set(&to_as_gstring, enums::MoveType::Castling);
                        }
                        _ => {}
                    };
                }
            }
        }
        legal_moves_for_godot
    }



    #[func]
    fn legal_put_moves_from_role(&self, role: enums::PieceRole) -> PackedStringArray
    {
        let mut legal_put_moves_for_godot = PackedStringArray::new();
        let role = match role {
            enums::PieceRole::Queen => Role::Queen,
            enums::PieceRole::Rook => Role::Rook,
            enums::PieceRole::Bishop => Role::Bishop,
            enums::PieceRole::Knight => Role::Knight,
            enums::PieceRole::Pawn => Role::Pawn,
            _ => Role::Pawn
        };

        for legal_move in self.position.legal_moves()
        {
            if let Move::Put { role: r, to } = legal_move && r == role
            {
                legal_put_moves_for_godot.push(&to.to_string().to_gstring());
            }
        }
        legal_put_moves_for_godot
    }


    #[func]
    fn apply_normal_move(&mut self, from: String, to: String)
    {
        let from_square = Square::from_ascii(from.as_bytes()).unwrap();
        let to_square = Square::from_ascii(to.as_bytes()).unwrap();
        let mut play_move_option = None;

        for legal_move in self.position.legal_moves()
        {
            // check if Godot move from-to square match Shakmaty legal move from-to square to find the Move object
            if legal_move.from().unwrap() == from_square && legal_move.to() == to_square
            {
                play_move_option = Some(legal_move);
                break;
            }
        }
        // Doing what you love is a great blessing.
        if let Some(play_move) = play_move_option
        {
            self.position_history.push(self.position.clone());
            self.position = self.position.clone().play(play_move).unwrap();
            self.position_hash_history.push(
                self.position.zobrist_hash::<Zobrist64>(EnPassantMode::Legal).0
            );

            if let Some(chess_ai) = &mut self.chess_ai
            {
                chess_ai.move_history_add_new(play_move);
            }
        }

        self.base_mut().emit_signal("move_applied", &[enums::MoveType::Normal.to_variant(), from.to_variant(), to.to_variant()]);
    }


    #[func]
    fn apply_en_passant_move(&mut self, from: String, to: String)
    {

        let from_square = Square::from_ascii(from.as_bytes()).unwrap();
        let to_square = Square::from_ascii(to.as_bytes()).unwrap();
        let mut play_move_option: Option<Move> = None;

        for legal_move in self.position.legal_moves()
        {
            // check if Godot move from-to square match Shakmaty legal move from-to square to find the Move object
            if legal_move.from().unwrap() == from_square && legal_move.to() == to_square
            {
                play_move_option = Some(legal_move);
                break;
            }
        }

        if let Some(play_move) = play_move_option
        {
            self.position_history.push(self.position.clone());
            self.position = self.position.clone().play(play_move).unwrap();
            self.position_hash_history.push(
                self.position.zobrist_hash::<Zobrist64>(EnPassantMode::Legal).0
            );

            if let Some(chess_ai) = &mut self.chess_ai
            {
                chess_ai.move_history_add_new(play_move);
            }
        }

        self.base_mut().emit_signal("move_applied", &[enums::MoveType::EnPassant.to_variant(), from.to_variant(), to.to_variant()]);
    }


    #[func]
    fn apply_castling_move(&mut self, from: String, to: String)
    {
        let from_square = Square::from_ascii(from.as_bytes()).unwrap();
        let to_square = Square::from_ascii(to.as_bytes()).unwrap();
        let mut play_move_option: Option<Move> = None;

        for legal_move in self.position.legal_moves()
        {
            // check if Godot move from-to square match Shakmaty legal move from-to square to find the Move object
            if legal_move.from().unwrap() == from_square && legal_move.to() == to_square
            {
                play_move_option = Some(legal_move);
                break;
            }
        }

        if let Some(play_move) = play_move_option
        {
            self.position_history.push(self.position.clone());
            self.position = self.position.clone().play(play_move).unwrap();
            self.position_hash_history.push(
                self.position.zobrist_hash::<Zobrist64>(EnPassantMode::Legal).0
            );

            if let Some(chess_ai) = &mut self.chess_ai
            {
                chess_ai.move_history_add_new(play_move);
            }
        }

        self.base_mut().emit_signal("move_applied", &[enums::MoveType::Castling.to_variant(), from.to_variant(), to.to_variant()]);
    }


    #[func]
    fn apply_promotion_move(&mut self, from: String, to: String, role: enums::PieceRole)
    {
        let from_square = Square::from_ascii(from.as_bytes()).unwrap();
        let to_square = Square::from_ascii(to.as_bytes()).unwrap();
        let mut play_move_option: Option<Move> = None;
        let new_role = match role {
            enums::PieceRole::King => Role::King, // only antichess mode
            enums::PieceRole::Queen => Role::Queen,
            enums::PieceRole::Bishop => Role::Bishop,
            enums::PieceRole::Knight => Role::Knight,
            enums::PieceRole::Rook => Role::Rook,
            _ => Role::Queen
        };

        for legal_move in self.position.legal_moves()
        {
            // check if Godot move from-to square match Shakmaty legal move from-to square to find the Move object
            if legal_move.from().unwrap() == from_square && legal_move.to() == to_square && legal_move.promotion().unwrap() == new_role
            {
                play_move_option = Some(legal_move);
                break;
            }
        }

        if let Some(play_move) = play_move_option
        {
            self.position_history.push(self.position.clone());
            self.position = self.position.clone().play(play_move).unwrap();
            self.position_hash_history.push(
                self.position.zobrist_hash::<Zobrist64>(EnPassantMode::Legal).0
            );
            // I will escape from here. If not with my body, with my soul.
            if let Some(chess_ai) = &mut self.chess_ai
            {
                chess_ai.move_history_add_new(play_move);
            }
        }

        self.base_mut().emit_signal("promotion_piece_updated", &[from.to_variant(), to.to_variant(), role.to_variant()]);
    }


    #[func]
    fn apply_put_move(&mut self, role: enums::PieceRole, to: String)
    {
        let role_object = match role {
            enums::PieceRole::Queen => Role::Queen,
            enums::PieceRole::Rook => Role::Rook,
            enums::PieceRole::Bishop => Role::Bishop,
            enums::PieceRole::Knight => Role::Knight,
            enums::PieceRole::Pawn => Role::Pawn,
            _ => Role::Queen
        };
        let to_square = Square::from_ascii(to.as_bytes()).unwrap();
        let mut play_move_option = None;

        for legal_move in self.position.legal_moves()
        {
            if let Move::Put{role: r, to: t} = legal_move && r == role_object && t == to_square
            {
                play_move_option = Some(legal_move);
                break;
            }
        }

        if let Some(play_move) = play_move_option
        {
            self.position_history.push(self.position.clone());
            self.position = self.position.clone().play(play_move).unwrap();
            self.position_hash_history.push(
                self.position.zobrist_hash::<Zobrist64>(EnPassantMode::Legal).0
            );

            if let Some(chess_ai) = &mut self.chess_ai
            {// You lost the lottery, your only chance.
                chess_ai.move_history_add_new(play_move);
            }
        }

        self.base_mut().emit_signal("put_move_applied", &[role.to_variant(), to.to_variant()]);
    }


    #[func]
    fn position_history_count(&self) -> i64
    {
        self.position_history.len() as i64
    }


    #[func]
    fn undo_last_move(&mut self, double_undo: bool)
    {
        // undo full move if double_undo, undo half move if not double_undo
        for _ in 0..2
        {
            if self.position_history.is_empty()
            {
                break;
            }

            let _ = self.position_hash_history.pop();
            self.position = self.position_history.pop().unwrap();

            if let Some(chess_ai) = &mut self.chess_ai
            {
                chess_ai.move_history_remove_last();
            }
            // Even just thinking about it is painful.
            if !double_undo
            {
                break;
            }
        }

        self.base_mut().emit_signal("undo_last_move_applied", &[double_undo.to_variant()]);
    }


    #[func]
    fn best_ai_move(&self, white_time_left: i64, black_time_left: i64) -> GString
    {
        let best_move = self.chess_ai.as_ref().unwrap().best_move(white_time_left, black_time_left);
        best_move.to_gstring()
    }


    #[func]
    fn stop_ai_thinking(&self)
    {
        self.chess_ai.as_ref().unwrap().stop_ai_thinking();
    }


    #[func]
    fn play_ai_move(&mut self, best_ai_move: String)
    {
        let play_move = UciMove::from_ascii(best_ai_move.as_bytes()).unwrap().to_move(&self.position).unwrap();
        let from = match play_move.from() {
            Some(square) => square.to_string(),
            None => String::new()
        };
        let to = play_move.to().to_string();

        match play_move
        {
            Move::Normal {..} =>
            {
                if play_move.is_promotion()
                {
                    let role = match play_move.promotion().unwrap() {
                        Role::King => enums::PieceRole::King, // only antichess mode
                        Role::Queen => enums::PieceRole::Queen,
                        Role::Rook => enums::PieceRole::Rook,
                        Role::Bishop => enums::PieceRole::Bishop,
                        Role::Knight => enums::PieceRole::Knight,
                        _ => enums::PieceRole::Queen
                    };
                    // AI made promotion move, don't call apply_promotion_move(), emit Godot signal, Godot will call apply_promotion_move() function
                    self.base_mut().emit_signal("promotion_move_played_by_ai", &[from.to_variant(), to.to_variant(), role.to_variant()]);
                }
                else
                {// I will be 20 years old forever.
                    self.apply_normal_move(from, to);
                }
            }
            Move::EnPassant {..} => self.apply_en_passant_move(from, to),
            Move::Castle {..} => self.apply_castling_move(from, to),
            Move::Put { role, .. } =>
            {
                let role = match role {
                    Role::Queen => enums::PieceRole::Queen,
                    Role::Rook => enums::PieceRole::Rook,
                    Role::Bishop => enums::PieceRole::Bishop,
                    Role::Knight => enums::PieceRole::Knight,
                    Role::Pawn => enums::PieceRole::Pawn,
                    _ => panic!()
                };
                self.apply_put_move(role, to);
            }
        }
    }


    #[func]
    fn white_checks(&self) -> i64
    {
        if let Some(remaining_checks) = self.position.remaining_checks()
        {
            3 - i64::from(remaining_checks.white)
        }
        else
        {
            0
        }
    }


    #[func]
    fn black_checks(&self) -> i64
    {
        if let Some(remaining_checks) = self.position.remaining_checks()
        {
            3 - i64::from(remaining_checks.black)
        }
        else
        {
            0
        }
    }


    #[func]
    fn king_in_danger_square(&self) -> GString
    {
        if self.position.is_check()
        {// any king is in danger
            GString::from(&self.position.board().king_of(self.position.turn()).unwrap().to_string())
        }
        else
        {// no king is in danger
            GString::new()
        }
    }


    #[func]
    fn match_finished_state(&self) -> enums::MatchFinishedState
    {
        match self.position.outcome()
        {
            Outcome::Known(shakmaty::KnownOutcome::Draw) =>
            {
                return enums::MatchFinishedState::FinishedDraw;
            }
            Outcome::Known(shakmaty::KnownOutcome::Decisive { winner: Color::White }) =>
            {
                return enums::MatchFinishedState::WhiteWon;
            }
            Outcome::Known(shakmaty::KnownOutcome::Decisive { winner: Color::Black }) =>
            {
                return enums::MatchFinishedState::BlackWon;
            }
            Outcome::Unknown => {}
        }

        // check 3 repeated positions
        if let Some(last_hash) = self.position_hash_history.last()
        {
            let mut repeated_position_count = 0u8;
            for hash in &self.position_hash_history
            {
                if hash == last_hash
                {
                    repeated_position_count += 1;
                }
            }
            if repeated_position_count >= 3
            {
                return enums::MatchFinishedState::FinishedDraw;
            }
        }

        // check halfmoves over 100
        if self.position.halfmoves() >= 100
        {
            return enums::MatchFinishedState::FinishedDraw;
        }
        // I wish everything were just a dream.
        enums::MatchFinishedState::NotFinished
    }
}
