//! The server hears that the owner is at the computer while they use the window, and only then.

use egui_kittest::kittest::Queryable;

use super::*;

fn told(desk: &mut Desk) -> usize {
    let requests = desk.requests().into_iter();
    requests
        .filter(|(_, method, _)| *method == "phoneAlerts.atDesk")
        .count()
}

fn moves(desk: &mut Desk, x: f32) {
    let to = egui::Event::PointerMoved(egui::pos2(x, 300.0));
    desk.harness.event(to);
    desk.steps(2);
}

fn alerting() -> Desk {
    let mut desk = Desk::new();
    desk.app().state.config["environment"]["capabilities"]["phoneAlerts"] = json!(true);
    desk.steps(2);
    desk
}

#[test]
fn a_window_in_use_tells_it_once_in_a_while() {
    let mut desk = alerting();
    assert_eq!(told(&mut desk), 0, "drawn, and not used");
    moves(&mut desk, 500.0);
    moves(&mut desk, 520.0);
    assert_eq!(told(&mut desk), 1);
    // Refused, nothing shows.
    let route = Route::Rpc("at-desk".into());
    desk.receive(Event::Failed(route, "Unknown method".into()));
    desk.steps(2);
    let shown = desk.harness.query_by_label_contains("Unknown method");
    assert!(shown.is_none());
}

#[test]
fn a_window_behind_another_or_an_older_server_tells_nothing() {
    let mut desk = alerting();
    desk.harness.input_mut().focused = false;
    moves(&mut desk, 500.0);
    assert_eq!(told(&mut desk), 0);

    let mut desk = Desk::new();
    moves(&mut desk, 500.0);
    assert_eq!(told(&mut desk), 0);
}
