//! Tests that a plugin can call the host's note ports extension

use clack_extensions::note_ports::{
    HostNotePorts, HostNotePortsImpl, NoteDialects, NotePortRescanFlags,
};
use clack_host::prelude::*;
use clack_plugin::prelude::*;
use std::cell::Cell;

struct MyPlugin;

impl Plugin for MyPlugin {
    type AudioProcessor<'a> = ();
    type Shared<'a> = ();
    type MainThread<'a> = MyPluginMainThread;
}

struct MyPluginMainThread;

impl PluginMainThread<'_, ()> for MyPluginMainThread {}

impl DefaultPluginFactory for MyPlugin {
    fn get_descriptor() -> PluginDescriptor {
        PluginDescriptor::new("my.plugin", "My plugin")
    }

    fn new_shared(_host: HostSharedHandle<'_>) -> Result<Self::Shared<'_>, PluginError> {
        Ok(())
    }

    fn new_main_thread(
        host: HostMainThreadHandle,
        _shared: &(),
    ) -> Result<MyPluginMainThread, PluginError> {
        let note_ports: HostNotePorts = host.get_extension().unwrap();
        assert_eq!(
            note_ports.supported_dialects(&host),
            NoteDialects::CLAP | NoteDialects::MIDI
        );
        note_ports.rescan(&host, NotePortRescanFlags::NAMES);
        Ok(MyPluginMainThread)
    }
}

struct MyHost;

impl HostHandlers for MyHost {
    type Shared<'a> = MyHostShared;
    type MainThread<'a> = MyHostMainThread;
    type AudioProcessor<'a> = ();

    fn declare_extensions(builder: &mut HostExtensions<Self>, _shared: &Self::Shared<'_>) {
        builder.register::<HostNotePorts>();
    }
}

struct MyHostShared;

impl SharedHandler<'_> for MyHostShared {
    fn request_restart(&self) {
        unimplemented!()
    }
    fn request_process(&self) {
        unimplemented!()
    }
    fn request_callback(&self) {
        unimplemented!()
    }
}

struct MyHostMainThread {
    rescanned: Cell<Option<NotePortRescanFlags>>,
}

impl MainThreadHandler<'_> for MyHostMainThread {}

impl HostNotePortsImpl for MyHostMainThread {
    fn supported_dialects(&self) -> NoteDialects {
        NoteDialects::CLAP | NoteDialects::MIDI
    }

    fn rescan(&self, flags: NotePortRescanFlags) {
        self.rescanned.set(Some(flags));
    }
}

#[test]
fn plugin_can_call_host_note_ports() {
    let host = HostInfo::new("host", "host", "host", "1.0").unwrap();

    let entry = PluginEntry::load_from_clack::<SinglePluginEntry<MyPlugin>>(c"/my/plugin").unwrap();
    let instance = PluginInstance::<MyHost>::new(
        |_| MyHostShared,
        |_| MyHostMainThread {
            rescanned: Cell::new(None),
        },
        &entry,
        c"my.plugin",
        &host,
    )
    .unwrap();

    assert_eq!(
        instance.access_handler(|h| h.rescanned.get()),
        Some(NotePortRescanFlags::NAMES)
    );
}
