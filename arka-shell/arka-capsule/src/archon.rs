//! Live read-only image status. GIO performs the D-Bus call asynchronously.
use gtk4::{gio, glib, prelude::*};

pub fn page() -> gtk4::Box {
    let page = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
    page.set_margin_top(24);
    page.set_margin_start(24);
    page.set_margin_end(24);
    let label = gtk4::Label::new(Some("Loading OS image status…"));
    label.set_wrap(true);
    label.set_selectable(true);
    let refresh = gtk4::Button::with_label("Refresh system status");
    page.append(&label);
    page.append(&refresh);
    let update = move || {
        let label = label.clone();
        glib::MainContext::default().spawn_local(async move {
            let result = async {
                let bus = gio::bus_get_future(gio::BusType::System).await?;
                bus.call_future(Some("org.arka.Archon1"), "/org/arka/Archon1",
                    "org.arka.Archon1", "GetSystemStatus", None, None,
                    gio::DBusCallFlags::NONE, 5000).await
            }.await;
            match result {
                Ok(value) => match value.get::<(String, String, bool, bool)>() {
                    Some((image, version, reboot, rollback)) => label.set_text(&format!(
                        "OS image: {image}\nVersion: {version}\nRestart required: {reboot}\nRollback available: {rollback}\n\nOS package changes require a verified image deployment. Image package installation is not yet available.")),
                    None => label.set_text("Archon returned an unsupported status format."),
                },
                Err(error) => label.set_text(&format!("Archon system status unavailable: {error}")),
            }
        });
    };
    update();
    refresh.connect_clicked(move |_| update());
    page
}
