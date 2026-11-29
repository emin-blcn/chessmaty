extends Control

signal setup_finished(data: Dictionary[String, Variant])

const time_per_side_values: PackedInt64Array = [
	15000, 30000, 45000, 60000, 90000, 120000, 180000, 240000, 300000, 360000, 420000, 480000, 540000, 600000,
	660000, 720000,780000, 840000, 900000, 960000, 1020000, 1080000, 1140000, 1200000, 1500000, 1800000, 2100000,
	2400000, 2700000, 3600000, 4500000, 5400000, 6300000, 7200000, 8100000, 9000000, 9900000, 10800000, -9999
]
const time_increment_values: PackedInt64Array = [
	0, 1000, 2000, 3000, 4000, 5000, 6000, 7000, 8000, 9000, 10000, 11000, 12000, 13000, 14000, 15000, 16000,
	17000, 18000, 19000, 20000, 25000, 30000, 35000, 40000, 45000, 60000, 90000, 120000, 150000, 180000
]

var data: Dictionary[String, Variant] = {
	"player_color": Enums.ChessColor.WHITE,
	"game_mode": Enums.GameMode.STANDARD,
	"connection_type": Enums.ConnectionType.LOCAL,
	"local_opponent": Enums.LocalOpponent.HUMAN,
	"chess960_fen": "-",
	"time_per_side": -9999,
	"time_increment": 0,
	"ai_skill_level": 0
}

@onready var player_color_button: Button = $player_color_button
@onready var game_mode_button: Button = $game_mode_button
@onready var game_mode_selection_node: ColorRect = $game_mode_selection
@onready var time_per_side_label: Label = $time_per_side_slider/time_per_side_label
@onready var time_increment_slider: HSlider = $time_increment_slider
@onready var time_increment_label: Label = $time_increment_slider/time_increment_label
@onready var opponent_button: Button = $opponent_button
@onready var ai_skill_level_slider: HSlider = $ai_skill_level_slider
@onready var ai_skill_level_label: Label = $ai_skill_level_slider/ai_skill_level_label


func _ready() -> void:
	$game_mode_selection/ItemList.select(0)


func _on_player_color_button_pressed() -> void:
	Sound.button_tick.play()
	match data.get("player_color"):
		Enums.ChessColor.WHITE:
			data.set("player_color", Enums.ChessColor.BLACK)
			player_color_button.text = "Player side: Black"
		Enums.ChessColor.BLACK:
			data.set("player_color", Enums.ChessColor.WHITE)
			player_color_button.text = "Player side: White"


func _on_game_mode_button_pressed() -> void:
	Sound.button_tick.play()
	game_mode_selection_node.show()


func _on_new_game_mode_selected(index: int) -> void:
	Sound.button_tick.play()
	var new_game_mode: Enums.GameMode = index as Enums.GameMode
	data.set("game_mode", new_game_mode)
	match new_game_mode:
		Enums.GameMode.STANDARD: game_mode_button.text = "Game mode: Standard"
		Enums.GameMode.CHESS960: game_mode_button.text = "Game mode: Chess960"
		Enums.GameMode.KING_OF_THE_HILL: game_mode_button.text = "Game mode: King Of The Hill"
		Enums.GameMode.THREE_CHECK: game_mode_button.text = "Game mode: Three-Check"
		Enums.GameMode.CRAZY_HOUSE: game_mode_button.text = "Game mode: Crazyhouse"
		Enums.GameMode.ANTICHESS: game_mode_button.text = "Game mode: Antichess"
		Enums.GameMode.ATOMIC: game_mode_button.text = "Game mode: Atomic"
		Enums.GameMode.HORDE: game_mode_button.text = "Game mode: Horde"
		Enums.GameMode.RACING_KINGS: game_mode_button.text = "Game mode: Racing Kings"
	game_mode_selection_node.hide()


func _on_opponent_button_pressed() -> void:
	Sound.button_tick.play()
	match data.get("local_opponent"):
		Enums.LocalOpponent.HUMAN:
			data.set("local_opponent", Enums.LocalOpponent.AI)
			opponent_button.text = "Opponent: AI"
			ai_skill_level_slider.show()
		Enums.LocalOpponent.AI:
			data.set("local_opponent", Enums.LocalOpponent.HUMAN)
			opponent_button.text = "Opponent: Human"
			ai_skill_level_slider.hide()


func _on_ai_skill_level_slider_value_changed(value: float) -> void:
	data.set("ai_skill_level", int(value))
	ai_skill_level_label.text = "AI skill level: " + str(int(value))


func _on_time_per_side_slider_value_changed(value: float) -> void:
	var new_time_per_side: int = time_per_side_values.get(int(value))
	data.set("time_per_side", new_time_per_side)

	if new_time_per_side == -9999:
		time_per_side_label.text = "Minutes per side: Unlimited"
		time_increment_slider.mouse_filter = Control.MOUSE_FILTER_IGNORE
		time_increment_slider.modulate.a = 0.5
		time_increment_label.modulate.a = 0.5
	else:
		var new_time_per_side_as_minute: float = new_time_per_side / 1000.0 / 60.0
		if str(new_time_per_side_as_minute).split(".").get(1) == "0":
			time_per_side_label.text = "Minutes per side: %d" %new_time_per_side_as_minute
		else:
			time_per_side_label.text = "Minutes per side: %s" %new_time_per_side_as_minute
		time_increment_slider.mouse_filter = Control.MOUSE_FILTER_STOP
		time_increment_slider.modulate.a = 1.0
		time_increment_label.modulate.a = 1.0


func _on_time_increment_slider_value_changed(value: float) -> void:
	var new_time_increment: int = time_increment_values.get(int(value))
	data.set("time_increment", new_time_increment)

	@warning_ignore("integer_division")
	time_increment_label.text = "Increment in seconds: %d" %(new_time_increment / 1000)


func _on_start_button_pressed() -> void:
	Sound.button_tick.play()
	if data.get("game_mode") == Enums.GameMode.CHESS960:
		data.set("chess960_fen", ChessLogic.random_chess960_fen())

	setup_finished.emit(data)
