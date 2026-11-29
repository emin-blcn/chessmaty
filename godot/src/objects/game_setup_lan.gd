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

var lan_peer: LanPeer = LanPeer.new()
var lan_host: LanHost = LanHost.new()
var data: Dictionary[String, Variant] = {
	"host_name": "New Match",
	"player_color": Enums.ChessColor.WHITE,
	"game_mode": Enums.GameMode.STANDARD,
	"connection_type": Enums.ConnectionType.LAN,
	"lan_stream": null,
	"chess960_fen": "-",
	"time_per_side": -9999,
	"time_increment": 0
}

@onready var master_scene: Control = get_tree().current_scene
@onready var create_host_setup_node: Control = $TabContainer/create/create_host_setup
@onready var host_name_line_edit: LineEdit = $TabContainer/create/create_host_setup/host_name_line_edit
@onready var game_mode_button: Button = $TabContainer/create/create_host_setup/game_mode_button
@onready var game_mode_selection_node: ColorRect = $TabContainer/create/create_host_setup/game_mode_selection
@onready var player_color_button: Button = $TabContainer/create/create_host_setup/player_color_button
@onready var time_per_side_label: Label = $TabContainer/create/create_host_setup/time_per_side_slider/time_per_side_label
@onready var time_increment_slider: HSlider = $TabContainer/create/create_host_setup/time_increment_slider
@onready var time_increment_label: Label = $TabContainer/create/create_host_setup/time_increment_slider/time_increment_label
@onready var wait_for_peer_node: Control = $TabContainer/create/wait_for_peer
@onready var refresh_host_list_button: Button = $TabContainer/join/refresh_host_list_button
@onready var elements_node: VBoxContainer = $TabContainer/join/ColorRect/ScrollContainer/elements
@onready var instance_element_node: Panel = $TabContainer/join/ColorRect/ScrollContainer/elements/instance_element


func _ready() -> void:
	$TabContainer/create/create_host_setup/game_mode_selection/ItemList.select(0)


func _on_game_setup_tab_changed(tab: int) -> void:
	Sound.button_tick.play()
	if tab == 1:
		discover_hosts()


func _on_tab_container_tab_changed(_tab: int) -> void:
	Sound.button_tick.play()


func _on_refresh_host_list_button_pressed() -> void:
	Sound.button_tick.play()
	discover_hosts()


func discover_hosts() -> void:
	refresh_host_list_button.disabled = true

	for element: Panel in elements_node.get_children():
		if element != instance_element_node:
			element.queue_free()

	WorkerThreadPool.add_task(_discover_hosts)


func _discover_hosts() -> void:
	var discovered_hosts: Dictionary[String, String] = lan_peer.discover_all_hosts()
	call_deferred(&"_on_discovered_all_hosts", discovered_hosts)


func _on_discovered_all_hosts(discovered_hosts: Dictionary[String, String]) -> void:
	for host_ip in discovered_hosts.keys():
		var received_params: Dictionary = JSON.parse_string(discovered_hosts.get(host_ip))
		var host_data: Dictionary[String, Variant] = {
			"host_name": received_params.get("host_name"),
			"player_color": int(received_params.get("player_color")) as Enums.ChessColor,
			"game_mode": int(received_params.get("game_mode")) as Enums.GameMode,
			"chess960_fen": received_params.get("chess960_fen"),
			"time_per_side": int(received_params.get("time_per_side")),
			"time_increment": int(received_params.get("time_increment"))
		}

		var new_element_node: Panel = instance_element_node.duplicate()
		var join_button: Button = new_element_node.get_node(^"join_button")

		join_button.pressed.connect(_on_join_button_pressed.bind(host_ip, host_data))

		new_element_node.get_node(^"host_name_label").text = host_data.get("host_name")

		var game_mode_label_text: String
		match host_data.get("game_mode"):
			Enums.GameMode.STANDARD: game_mode_label_text = "Standard"
			Enums.GameMode.CHESS960: game_mode_label_text = "Chess960"
			Enums.GameMode.KING_OF_THE_HILL: game_mode_label_text = "King Of The Hill"
			Enums.GameMode.THREE_CHECK: game_mode_label_text = "Three-Check"
			Enums.GameMode.CRAZY_HOUSE: game_mode_label_text = "Crazyhouse"
			Enums.GameMode.ANTICHESS: game_mode_label_text = "Antichess"
			Enums.GameMode.ATOMIC: game_mode_label_text = "Atomic"
			Enums.GameMode.HORDE: game_mode_label_text = "Horde"
			Enums.GameMode.RACING_KINGS: game_mode_label_text = "Racing Kings"

		new_element_node.get_node(^"HBoxContainer/game_mode_label").text = "game mode (" + game_mode_label_text + ")"

		match host_data.get("player_color"):
			Enums.ChessColor.WHITE:
				new_element_node.get_node(^"HBoxContainer/player_color_label").text = "Player side (white)"
			Enums.ChessColor.BLACK:
				new_element_node.get_node(^"HBoxContainer/player_color_label").text = "Player side (black)"

		if host_data.get("time_per_side") == -9999:
			new_element_node.get_node(^"HBoxContainer2/minute_per_side_label").text = "no time limit"
			new_element_node.get_node(^"HBoxContainer2/increment_second_label").hide()
		else:
			@warning_ignore_start("integer_division")
			var minute_per_side: float = float(host_data.get("time_per_side")) / 60.0 / 1000.0
			if str(minute_per_side).split(".").get(1) == "0":
				new_element_node.get_node(^"HBoxContainer2/minute_per_side_label").text = "minute per side (" + str(int(host_data.get("time_per_side")) / 60 / 1000) + ")"
			else:
				new_element_node.get_node(^"HBoxContainer2/minute_per_side_label").text = "minute per side (" + str(host_data.get("time_per_side") / 60 / 1000) + ")"

			if host_data.get("time_increment") == 0:
				new_element_node.get_node(^"HBoxContainer2/increment_second_label").text = "no time increment"
			else:
				new_element_node.get_node(^"HBoxContainer2/increment_second_label").text = "increment in seconds (" + str(host_data.get("time_increment") / 1000) + ")"
			@warning_ignore_restore("integer_division")

		elements_node.add_child(new_element_node)
		new_element_node.show()

	refresh_host_list_button.disabled = false


func _on_join_button_pressed(host_ip: String, host_data: Dictionary[String, Variant]) -> void:
	Sound.button_tick.play()
	var is_accepted_join_request: bool = lan_peer.join_host(host_ip)
	if !is_accepted_join_request:
		return

	Sound.peer_joined.play()
	data.set("host_name", host_data.get("host_name"))
	data.set("player_color", Enums.ChessColor.WHITE if host_data.get("player_color") == Enums.ChessColor.BLACK else Enums.ChessColor.BLACK)
	data.set("game_mode", host_data.get("game_mode"))
	data.set("lan_stream", lan_peer)
	data.set("chess960_fen", host_data.get("chess960_fen"))
	data.set("time_per_side", host_data.get("time_per_side"))
	data.set("time_increment", host_data.get("time_increment"))

	lan_host = null
	setup_finished.emit(data)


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


func _on_time_per_side_slider_value_changed(value: float) -> void:
	var new_time_per_side: int = time_per_side_values.get(int(value))
	data.set("time_per_side", new_time_per_side)

	if new_time_per_side == -9999:
		time_per_side_label.text = "Minutes per side: Unlimited"
		time_increment_slider.mouse_filter = Control.MOUSE_FILTER_IGNORE
		time_increment_slider.modulate.a = 0.5
		time_increment_label.modulate.a = 0.5
	else:
		var new_time_per_side_as_minute: float = new_time_per_side / 60.0 / 1000.0
		if str(new_time_per_side_as_minute).split(".").get(1) == "0":
			time_per_side_label.text = "Minutes per side: " + str(int(new_time_per_side_as_minute))
		else:
			time_per_side_label.text = "Minutes per side: " + str(new_time_per_side_as_minute)
		time_increment_slider.mouse_filter = Control.MOUSE_FILTER_STOP
		time_increment_slider.modulate.a = 1.0
		time_increment_label.modulate.a = 1.0


func _on_time_increment_slider_value_changed(value: float) -> void:
	var new_time_increment: int = time_increment_values.get(int(value))
	data.set("time_increment", new_time_increment)

	@warning_ignore("integer_division")
	time_increment_label.text = "Increment in seconds: %d" %(new_time_increment / 1000)


func _on_crate_host_button_pressed() -> void:
	Sound.button_tick.play()
	wait_for_peer()


func wait_for_peer() -> void:
	create_host_setup_node.hide()
	wait_for_peer_node.show()

	WorkerThreadPool.add_task(_wait_for_peer)


func _wait_for_peer() -> void:
	data.set("host_name", host_name_line_edit.text)
	if data.get("game_mode") == Enums.GameMode.CHESS960:
		data.set("chess960_fen", ChessLogic.random_chess960_fen())

	var peer_joined: bool = lan_host.wait_for_peer(data)
	match peer_joined:
		true:
			Sound.peer_joined.call_deferred(&"play")
			call_deferred(&"_on_join_request_received_from_peer")
		false: # waiting is cancelled.
			wait_for_peer_node.call_deferred(&"hide")
			create_host_setup_node.call_deferred(&"show")


func _on_join_request_received_from_peer() -> void:
	data.set("lan_stream", lan_host)
	lan_peer = null
	setup_finished.emit(data)


func _on_cancel_waiting_for_peer_button_pressed() -> void:
	Sound.button_tick.play()
	cancel_waiting_for_peer()


func cancel_waiting_for_peer() -> void:
	lan_host.cancel_waiting_for_peer()
