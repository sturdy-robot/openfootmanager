//! MCP tool implementations: squad

use mcp_results::squad::{
    FormationChanged, LineupSlotView, MatchRolesUpdated, PlayStyleChanged, PlayerRoleUpdated,
    RoleHolder, SetPiecesAssigned, SlotPositionChanged, SquadOverview, SquadPlayer,
    StartingXiUpdated,
};

use crate::mcp_server::context::McpContext;
use crate::mcp_server::tools_impl::helpers::{
    age_from_dob, format_position, require_game, serde_label, user_team,
};
use ofm_core::state::Career;
use std::sync::Arc;

// ─── squad_get ──────────────────────────────────────────────────────────────

pub fn squad_get<R: tauri::Runtime>(ctx: Arc<McpContext<R>>) -> Result<SquadOverview, String> {
    let game = require_game(&ctx.state_manager)?;
    let team = user_team(&game)?;
    let team_id = team.id.as_str();

    let mut squad: Vec<&domain::player::Player> = game
        .players
        .iter()
        .filter(|p| p.team_id.as_deref() == Some(team_id))
        .collect();

    // Sort: starting XI first (by starting_xi_ids order), then rest by OVR descending
    squad.sort_by(|a, b| {
        let a_in_xi = team.starting_xi_ids.contains(&a.id);
        let b_in_xi = team.starting_xi_ids.contains(&b.id);
        match (a_in_xi, b_in_xi) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => b.ovr.cmp(&a.ovr),
        }
    });

    let players = squad
        .iter()
        .map(|p| SquadPlayer {
            id: p.id.clone(),
            name: p.match_name.clone(),
            in_starting_xi: team.starting_xi_ids.contains(&p.id),
            injured: p.injury.is_some(),
            position: format_position(&p.position).to_string(),
            age: age_from_dob(&p.date_of_birth, &game),
            ovr: p.ovr,
            condition: p.condition,
            morale: p.morale,
            wage: p.wage(),
            contract_end: p.contract_end().map(str::to_string),
        })
        .collect();

    let starting_xi = team
        .starting_xi_ids
        .iter()
        .filter_map(|id| game.players.iter().find(|p| p.id == *id))
        .map(|p| format!("{} {}", format_position(&p.position), p.match_name))
        .collect();

    let slots = lineup_slots(&game)?;

    Ok(SquadOverview {
        team_name: team.name.clone(),
        players,
        starting_xi,
        formation: team.formation.clone(),
        play_style: serde_label(&team.play_style),
        slots,
    })
}

/// The eleven's slots as the lineup projection holds them: the position each plays and the ones it
/// may be moved to. The projection is the one source, as for the screen.
fn lineup_slots(game: &ofm_core::game::Game) -> Result<Vec<LineupSlotView>, String> {
    let lineup = ofm_core::tactics_lineup::tactics_lineup(game)?;
    Ok(lineup
        .eleven
        .iter()
        .enumerate()
        .map(|(slot_index, slot)| LineupSlotView {
            slot_index,
            position: serde_label(&slot.position),
            player_name: game
                .players
                .iter()
                .find(|player| player.id == slot.player_id)
                .map_or_else(
                    || slot.player_id.clone(),
                    |player| player.match_name.clone(),
                ),
            can_become: slot.can_become.iter().map(serde_label).collect(),
        })
        .collect())
}

// ─── squad_set_slot_position ────────────────────────────────────────────────

/// Moves one slot of the formation to another position of its line, as the screen's position select
/// does (`set_slot_position_internal`): the same checks, the same refusals, the same save.
pub fn squad_set_slot_position<R: tauri::Runtime>(
    ctx: Arc<McpContext<R>>,
    slot_index: usize,
    position: String,
) -> Result<SlotPositionChanged, String> {
    crate::commands::squad::set_slot_position_internal(
        &ctx.state_manager,
        Career::Active,
        slot_index,
        &position,
    )?;

    let game = require_game(&ctx.state_manager)?;
    let lineup = ofm_core::tactics_lineup::tactics_lineup(&game)?;
    // A slot no player stands in (a club short of eleven) is still the manager's to move.
    let slot = lineup.eleven.get(slot_index);
    let changed = SlotPositionChanged {
        slot_index,
        player_name: slot.and_then(|slot| {
            game.players
                .iter()
                .find(|player| player.id == slot.player_id)
                .map(|player| player.match_name.clone())
        }),
        position: lineup
            .slot_positions
            .get(slot_index)
            .map(serde_label)
            .unwrap_or(position),
        formation: lineup.formation.clone(),
        can_become: slot
            .map(|slot| slot.can_become.iter().map(serde_label).collect())
            .unwrap_or_default(),
    };

    {
        use tauri::Emitter;
        let _ = ctx.app_handle.emit("game-state-changed", ());
    }

    Ok(changed)
}

// ─── squad_set_starting_xi ─────────────────────────────────────────────────

pub fn squad_set_starting_xi(
    ctx: Arc<McpContext>,
    player_ids: Vec<String>,
) -> Result<StartingXiUpdated, String> {
    // Call the internal function from commands/squad.rs
    crate::commands::squad::set_starting_xi_internal(
        &ctx.state_manager,
        Career::Active,
        player_ids.clone(),
    )?;

    let game = require_game(&ctx.state_manager)?;
    let team = user_team(&game)?;

    // Format the starting XI
    let xi_names: Vec<String> = player_ids
        .iter()
        .map(|id| {
            game.players
                .iter()
                .find(|p| p.id == *id)
                .map(|p| format!("{} {}", format_position(&p.position), p.match_name))
                .unwrap_or_else(|| id.clone())
        })
        .collect();

    // Notify GUI
    {
        use tauri::Emitter;
        let _ = ctx.app_handle.emit("game-state-changed", ());
    }

    Ok(StartingXiUpdated {
        starting_xi: xi_names,
        formation: team.formation.clone(),
    })
}

// ─── squad_set_formation ────────────────────────────────────────────────────

// ─── squad_set_formation ────────────────────────────────────────────────────

pub fn squad_set_formation(
    ctx: Arc<McpContext>,
    formation: String,
) -> Result<FormationChanged, String> {
    crate::commands::squad::set_formation_internal(&ctx.state_manager, Career::Active, &formation)?;

    let game = require_game(&ctx.state_manager)?;
    let team = user_team(&game)?;

    // Notify GUI
    {
        use tauri::Emitter;
        let _ = ctx.app_handle.emit("game-state-changed", ());
    }

    Ok(FormationChanged {
        formation: team.formation.clone(),
    })
}

// ─── squad_set_play_style ───────────────────────────────────────────────────

// ─── squad_set_play_style ───────────────────────────────────────────────────

pub fn squad_set_play_style(
    ctx: Arc<McpContext>,
    play_style: String,
) -> Result<PlayStyleChanged, String> {
    crate::commands::squad::set_play_style_internal(
        &ctx.state_manager,
        Career::Active,
        &play_style,
    )?;

    let game = require_game(&ctx.state_manager)?;
    let team = user_team(&game)?;

    {
        use tauri::Emitter;
        let _ = ctx.app_handle.emit("game-state-changed", ());
    }

    Ok(PlayStyleChanged {
        play_style: serde_label(&team.play_style),
    })
}

// ─── squad_set_match_roles ───────────────────────────────────────────────────

// ─── squad_set_match_roles ───────────────────────────────────────────────────

pub fn squad_set_match_roles(
    ctx: Arc<McpContext>,
    captain: Option<String>,
    vice_captain: Option<String>,
    penalty_taker: Option<String>,
    free_kick_taker: Option<String>,
    corner_taker: Option<String>,
) -> Result<MatchRolesUpdated, String> {
    let match_roles = domain::team::MatchRoles {
        captain: captain.clone(),
        vice_captain: vice_captain.clone(),
        penalty_taker: penalty_taker.clone(),
        free_kick_taker: free_kick_taker.clone(),
        corner_taker: corner_taker.clone(),
    };

    crate::commands::squad::set_team_match_roles_internal(
        &ctx.state_manager,
        Career::Active,
        match_roles,
    )?;

    {
        use tauri::Emitter;
        let _ = ctx.app_handle.emit("game-state-changed", ());
    }

    Ok(MatchRolesUpdated {
        captain,
        vice_captain,
        penalty_taker,
        free_kick_taker,
        corner_taker,
    })
}

// ─── squad_auto_set_pieces ──────────────────────────────────────────────────

// ─── squad_auto_set_pieces ──────────────────────────────────────────────────

pub fn squad_auto_set_pieces(ctx: Arc<McpContext>) -> Result<SetPiecesAssigned, String> {
    let game = require_game(&ctx.state_manager)?;
    let team = user_team(&game)?;

    let result = crate::commands::squad::auto_select_set_pieces_internal(
        &ctx.state_manager,
        &team.starting_xi_ids,
    )?;

    // Apply the auto-selected roles
    let match_roles = domain::team::MatchRoles {
        captain: result
            .get("captain")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        vice_captain: team.match_roles.vice_captain.clone(),
        penalty_taker: result
            .get("penalty_taker")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        free_kick_taker: result
            .get("free_kick_taker")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        corner_taker: result
            .get("corner_taker")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
    };

    crate::commands::squad::set_team_match_roles_internal(
        &ctx.state_manager,
        Career::Active,
        match_roles,
    )?;

    let game = require_game(&ctx.state_manager)?;

    let roles = &user_team(&game)?.match_roles;
    let holder = |id: &Option<String>| {
        let id = id.as_ref()?;
        let player = game.players.iter().find(|p| p.id == *id)?;
        Some(RoleHolder {
            player_id: id.clone(),
            player_name: player.match_name.clone(),
        })
    };
    let assigned = SetPiecesAssigned {
        captain: holder(&roles.captain),
        penalty_taker: holder(&roles.penalty_taker),
        free_kick_taker: holder(&roles.free_kick_taker),
        corner_taker: holder(&roles.corner_taker),
    };

    {
        use tauri::Emitter;
        let _ = ctx.app_handle.emit("game-state-changed", ());
    }

    Ok(assigned)
}

// ─── squad_set_player_role ──────────────────────────────────────────────────

// ─── squad_set_player_role ──────────────────────────────────────────────────

pub fn squad_set_player_role(
    ctx: Arc<McpContext>,
    player_id: String,
    squad_role: String,
) -> Result<PlayerRoleUpdated, String> {
    crate::commands::squad::set_player_squad_role_internal(
        &ctx.state_manager,
        Career::Active,
        &player_id,
        &squad_role,
    )?;

    let game = require_game(&ctx.state_manager)?;
    let player_name = game
        .players
        .iter()
        .find(|p| p.id == player_id)
        .map(|p| p.match_name.clone())
        .unwrap_or_else(|| player_id.clone());

    {
        use tauri::Emitter;
        let _ = ctx.app_handle.emit("game-state-changed", ());
    }

    Ok(PlayerRoleUpdated {
        player_id,
        player_name,
        squad_role,
    })
}

// ─── training_get ───────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::{squad_get, squad_set_slot_position};
    use crate::mcp_server::tools_impl::helpers::mock_context;
    use chrono::{TimeZone, Utc};
    use domain::manager::Manager;
    use domain::player::{Player, PlayerAttributes, Position};
    use domain::team::Team;
    use ofm_core::clock::GameClock;
    use ofm_core::game::Game;
    use ofm_core::player_rating::{formation_slots, team_slots};
    use ofm_core::state::{Career, StateManager};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use tauri::Listener;

    const CLUB: &str = "team-1";

    fn attributes() -> PlayerAttributes {
        PlayerAttributes {
            pace: 60,
            stamina: 60,
            strength: 60,
            agility: 60,
            passing: 60,
            shooting: 60,
            tackling: 60,
            dribbling: 60,
            defending: 60,
            positioning: 60,
            vision: 60,
            decisions: 60,
            composure: 60,
            aggression: 60,
            teamwork: 60,
            leadership: 60,
            handling: 30,
            reflexes: 30,
            aerial: 60,
        }
    }

    /// The club's eleven in 4-4-2's own positions ("s0".."s10", slot 6 a centre midfielder named
    /// "Mid Six"), saved in slot order; only the first `starters` of them exist.
    fn game_of(starters: usize) -> Game {
        let slots = formation_slots("4-4-2");
        let players: Vec<Player> = slots
            .iter()
            .take(starters)
            .enumerate()
            .map(|(slot, position)| {
                let mut player = Player::new(
                    format!("s{slot}"),
                    if slot == 6 {
                        "Mid Six".to_string()
                    } else {
                        format!("Starter {slot}")
                    },
                    format!("Full {slot}"),
                    "1998-01-01".to_string(),
                    "England".to_string(),
                    position.clone(),
                    attributes(),
                );
                player.natural_position = position.clone();
                player.team_id = Some(CLUB.to_string());
                player
            })
            .collect();
        let mut team = Team::new(
            CLUB.to_string(),
            "User FC".to_string(),
            "USR".to_string(),
            "England".to_string(),
            "London".to_string(),
            "User Ground".to_string(),
            25_000,
        );
        team.manager_id = Some("manager-1".to_string());
        team.formation = "4-4-2".to_string();
        team.starting_xi_ids = players.iter().map(|player| player.id.clone()).collect();
        let mut manager = Manager::new(
            "manager-1".to_string(),
            "Test".to_string(),
            "Manager".to_string(),
            "1980-01-01".to_string(),
            "England".to_string(),
        );
        manager.hire(CLUB.to_string());
        let clock = GameClock::new(Utc.with_ymd_and_hms(2026, 8, 1, 12, 0, 0).unwrap());
        Game::new(clock, manager, vec![team], players, vec![], vec![])
    }

    /// The tool's context over `game`, and the app that counts the change events it emits.
    struct Harness {
        app: tauri::App<tauri::test::MockRuntime>,
        state: Arc<StateManager>,
        events: Arc<AtomicUsize>,
        _saves: tempfile::TempDir,
        saves: std::path::PathBuf,
    }

    fn harness(game: Game) -> Harness {
        let saves = tempfile::tempdir().expect("temporary save directory");
        let state = Arc::new(StateManager::new());
        state.set_game(game);
        let app = tauri::test::mock_app();
        let events = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&events);
        app.handle().listen("game-state-changed", move |_| {
            counted.fetch_add(1, Ordering::SeqCst);
        });
        let path = saves.path().to_path_buf();
        Harness {
            app,
            state,
            events,
            _saves: saves,
            saves: path,
        }
    }

    impl Harness {
        fn context(&self) -> Arc<crate::mcp_server::context::McpContext<tauri::test::MockRuntime>> {
            let save_manager =
                db::save_manager::SaveManager::init(&self.saves).expect("save manager");
            mock_context(&self.app, Arc::clone(&self.state), save_manager)
        }

        fn saved_slots(&self) -> Vec<Position> {
            self.state
                .get_game(|game| team_slots(&game.teams[0]))
                .expect("the game is installed")
        }
    }

    /// Given the club's 4-4-2 with a centre midfielder in slot 6
    /// When an agent moves slot 6 to defensive midfield through the tool
    /// Then the result names the slot, the player and the new position, the saved team has the same
    ///      slots as when the UI's `set_slot_position_internal` moves it, and the game is told once.
    #[test]
    fn the_tool_moves_a_slot_as_the_screen_does() {
        let through_the_tool = harness(game_of(11));
        let through_the_screen = harness(game_of(11));

        let changed = squad_set_slot_position(
            through_the_tool.context(),
            6,
            "DefensiveMidfielder".to_string(),
        )
        .expect("the slot moves");
        crate::commands::squad::set_slot_position_internal(
            &through_the_screen.state,
            Career::Active,
            6,
            "DefensiveMidfielder",
        )
        .expect("the slot moves");

        assert_eq!(changed.slot_index, 6);
        assert_eq!(changed.player_name.as_deref(), Some("Mid Six"));
        assert_eq!(changed.position, "DefensiveMidfielder");
        assert_eq!(changed.formation, "4-4-2");
        assert!(changed
            .can_become
            .contains(&"CentralMidfielder".to_string()));
        assert!(changed
            .can_become
            .contains(&"DefensiveMidfielder".to_string()));
        assert!(!changed.can_become.contains(&"Striker".to_string()));
        assert_eq!(
            through_the_tool.saved_slots()[6],
            Position::DefensiveMidfielder
        );
        assert_eq!(
            through_the_tool.saved_slots(),
            through_the_screen.saved_slots()
        );
        assert_eq!(through_the_tool.events.load(Ordering::SeqCst), 1);
    }

    /// Given the club's 4-4-2
    /// When an agent moves a midfield slot to a striker's position, or names a slot the formation
    ///      does not have
    /// Then each is refused with the key the screen gets, nothing is saved, and the game is not told.
    #[test]
    fn a_refused_move_keeps_the_key_saves_nothing_and_tells_nobody() {
        let refused = harness(game_of(11));

        let other_line = squad_set_slot_position(refused.context(), 6, "Striker".to_string());
        let beyond =
            squad_set_slot_position(refused.context(), 11, "CentralMidfielder".to_string());

        assert_eq!(
            other_line.err().as_deref(),
            Some("be.error.slotPositionOtherLine")
        );
        assert_eq!(beyond.err().as_deref(), Some("be.error.slotOutOfRange"));
        assert_eq!(refused.saved_slots(), formation_slots("4-4-2"));
        assert_eq!(refused.events.load(Ordering::SeqCst), 0);
    }

    /// Given a club with ten players, so slot 10 has nobody in it
    /// When an agent moves that vacant slot within its line
    /// Then the move is saved and the result says no player stands there.
    #[test]
    fn a_vacant_slot_can_be_moved_and_has_no_player() {
        let short = harness(game_of(10));

        let changed = squad_set_slot_position(short.context(), 10, "LeftWinger".to_string())
            .expect("a vacant slot moves");

        assert_eq!(changed.player_name, None);
        assert_eq!(changed.position, "LeftWinger");
        assert_eq!(short.saved_slots()[10], Position::LeftWinger);
    }

    /// Given the club's eleven, and then slot 6 moved to defensive midfield
    /// When the squad overview is read
    /// Then it lists one slot per starter with the position it plays and what it may be, so an agent
    ///      can choose a move without a second call, and the moved slot shows its new position.
    #[test]
    fn the_overview_lists_the_slots_an_agent_can_move() {
        let club = harness(game_of(11));

        let before = squad_get(club.context()).expect("the overview");
        squad_set_slot_position(club.context(), 6, "DefensiveMidfielder".to_string())
            .expect("the slot moves");
        let after = squad_get(club.context()).expect("the overview");

        assert_eq!(before.slots.len(), 11);
        assert_eq!(before.slots[6].slot_index, 6);
        assert_eq!(before.slots[6].position, "CentralMidfielder");
        assert_eq!(before.slots[6].player_name, "Mid Six");
        assert!(before.slots[6]
            .can_become
            .contains(&"DefensiveMidfielder".to_string()));
        assert_eq!(before.slots[0].can_become, vec!["Goalkeeper".to_string()]);
        assert_eq!(after.slots[6].position, "DefensiveMidfielder");
        assert_eq!(after.slots[5].position, "LeftMidfielder");
    }
}
