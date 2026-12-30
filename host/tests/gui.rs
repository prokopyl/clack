//! Tests for the GUI extension.

use clack_extensions::gui::{
    GuiConfiguration, GuiError, GuiSize, HostGui, HostGuiImpl, PluginGui, PluginGuiImpl, Window,
};
use clack_extensions::log::{HostLog, HostLogImpl, LogSeverity};
use clack_host::prelude::*;
use clack_plugin::prelude::*;
use std::sync::Mutex;

struct TestPlugin;

impl Plugin for TestPlugin {
    type AudioProcessor<'a> = ();
    type Shared<'a> = ();
    type MainThread<'a> = TestPluginMainThread;

    fn declare_extensions(
        builder: &mut PluginExtensions<Self>,
        _shared: Option<&Self::Shared<'_>>,
    ) {
        builder.register::<PluginGui>();
    }
}

struct TestPluginMainThread;

impl PluginMainThread<'_, ()> for TestPluginMainThread {}

impl PluginGuiImpl for TestPluginMainThread {
    fn is_api_supported(&self, _configuration: GuiConfiguration) -> bool {
        true
    }

    fn get_preferred_api(&self) -> Option<GuiConfiguration<'_>> {
        None
    }

    fn create(&self, _configuration: GuiConfiguration) -> Result<(), PluginError> {
        Ok(())
    }

    fn destroy(&self) {}

    fn set_scale(&self, _scale: f64) -> Result<(), PluginError> {
        Ok(())
    }

    fn get_size(&self) -> Option<GuiSize> {
        Some(GuiSize {
            width: 100,
            height: 100,
        })
    }

    fn set_size(&self, size: GuiSize) -> Result<(), PluginError> {
        if size.width > 500 {
            Err(PluginError::Message("Size too large"))
        } else {
            Ok(())
        }
    }

    fn set_parent(&self, _window: Window) -> Result<(), PluginError> {
        Ok(())
    }

    fn set_transient(&self, _window: Window) -> Result<(), PluginError> {
        Ok(())
    }

    fn show(&self) -> Result<(), PluginError> {
        Ok(())
    }

    fn hide(&self) -> Result<(), PluginError> {
        Ok(())
    }
}

impl DefaultPluginFactory for TestPlugin {
    fn get_descriptor() -> PluginDescriptor {
        PluginDescriptor::new("test-gui-size", "Test GUI Size")
    }

    fn new_shared(host: HostSharedHandle<'_>) -> Result<Self::Shared<'_>, PluginError> {
        if let Some(gui) = host.get_extension::<HostGui>() {
            assert_eq!(gui.request_show(&host), Err(GuiError::RequestShowError));
            assert_eq!(gui.request_hide(&host), Err(GuiError::RequestHideError));
            assert_eq!(
                gui.request_resize(&host, 0, 1),
                Err(GuiError::RequestResizeError)
            );
            assert_eq!(
                gui.request_resize(&host, 600, 600),
                Err(GuiError::RequestResizeError)
            );
            gui.request_resize(&host, 100, 100)?;
        }
        Ok(())
    }

    fn new_main_thread(
        _host: HostMainThreadHandle,
        _shared: &(),
    ) -> Result<TestPluginMainThread, PluginError> {
        Ok(TestPluginMainThread)
    }
}

struct TestHost;

impl HostHandlers for TestHost {
    type Shared<'a> = ();
    type MainThread<'a> = ();
    type AudioProcessor<'a> = ();
}

#[test]
fn set_size_returns_error_when_plugin_fails() {
    let host_info = HostInfo::new("test", "test", "https://example.com", "1.0").unwrap();
    let entry = PluginEntry::load_from_clack::<SinglePluginEntry<TestPlugin>>(c"").unwrap();
    let mut plugin =
        PluginInstance::<TestHost>::new(|_| (), |_| (), &entry, c"test-gui-size", &host_info)
            .unwrap();

    let plugin_handle = plugin.plugin_handle();
    let gui: PluginGui = plugin_handle
        .get_extension()
        .expect("PluginGui extension not found");

    // Valid size should succeed
    let ok_result = gui.set_size(
        &plugin_handle,
        GuiSize {
            width: 200,
            height: 200,
        },
    );
    assert!(ok_result.is_ok());

    // Invalid size where plugin returns Err should fail with GuiError::SetSizeError
    let err_result = gui.set_size(
        &plugin_handle,
        GuiSize {
            width: 600,
            height: 600,
        },
    );
    assert_eq!(err_result, Err(GuiError::SetSizeError));
}

#[derive(Default)]
struct GuiHost {
    log: Mutex<Vec<String>>,
}

impl HostHandlers for GuiHost {
    type Shared<'a> = Self;
    type MainThread<'a> = ();
    type AudioProcessor<'a> = ();

    fn declare_extensions(builder: &mut HostExtensions<Self>, _: &Self) {
        builder.register::<HostGui>().register::<HostLog>();
    }
}

impl SharedHandler<'_> for GuiHost {
    fn request_restart(&self) {}
    fn request_process(&self) {}
    fn request_callback(&self) {}
}

impl HostLogImpl for GuiHost {
    fn log(&self, _: LogSeverity, message: &str) {
        self.log.lock().unwrap().push(message.to_owned());
    }
}

impl HostGuiImpl for GuiHost {
    fn should_log_gui_error(&self, error: &HostError) -> bool {
        !matches!(error, HostError::Message("Denied"))
    }

    fn resize_hints_changed(&self) {}

    fn request_resize(&self, size: GuiSize) -> Result<(), HostError> {
        match size.width {
            0 => Err(HostError::Message("Denied")),
            501.. => Err(HostError::Message("Failed")),
            _ => Ok(()),
        }
    }

    fn request_show(&self) -> Result<(), HostError> {
        Err(HostError::Message("Denied"))
    }

    fn request_hide(&self) -> Result<(), HostError> {
        Err(HostError::Message("Denied"))
    }

    fn closed(&self, _: bool) {}
}

#[test]
fn host_can_deny_gui_requests_without_logging() {
    let host_info = HostInfo::new("test", "test", "https://example.com", "1.0").unwrap();
    let entry = PluginEntry::load_from_clack::<SinglePluginEntry<TestPlugin>>(c"").unwrap();
    let plugin = PluginInstance::<GuiHost>::new(
        |_| GuiHost::default(),
        |_| (),
        &entry,
        c"test-gui-size",
        &host_info,
    )
    .unwrap();

    plugin.access_shared_handler(|host| assert_eq!(*host.log.lock().unwrap(), ["Failed"]));
}
