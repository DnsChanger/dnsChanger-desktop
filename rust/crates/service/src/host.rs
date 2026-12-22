//! Runs the pipe server under the service control manager.

use std::ffi::OsString;
use std::time::Duration;

use dnsc_core::privileged::execute;
use dnsc_infrastructure::log::FileLog;
use dnsc_infrastructure::windows::pipe::{PIPE_NAME, serve};
use dnsc_infrastructure::windows::{WindowsDnsGateway, WindowsNetwork};
use windows_service::service::{
    ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus, ServiceType,
};
use windows_service::service_control_handler::{self, ServiceControlHandlerResult};
use windows_service::{define_windows_service, service_dispatcher};

use crate::SERVICE_NAME;

define_windows_service!(entry_point, service_main);

pub fn run() -> Result<(), String> {
    service_dispatcher::start(SERVICE_NAME, entry_point).map_err(|error| error.to_string())
}

fn service_main(_arguments: Vec<OsString>) {
    if let Err(error) = host() {
        FileLog::for_current_user().error(&format!("service: {error}"));
    }
}

fn host() -> Result<(), Box<dyn std::error::Error>> {
    let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
    let mut stop = Some(stop);

    let status = service_control_handler::register(SERVICE_NAME, move |control| match control {
        ServiceControl::Stop | ServiceControl::Shutdown => {
            if let Some(stop) = stop.take() {
                let _ = stop.send(());
            }

            ServiceControlHandlerResult::NoError
        }
        ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
        _ => ServiceControlHandlerResult::NotImplemented,
    })?;

    let report = |state: ServiceState, exit: u32| {
        status.set_service_status(ServiceStatus {
            service_type: ServiceType::OWN_PROCESS,
            current_state: state,
            controls_accepted: if state == ServiceState::Running {
                ServiceControlAccept::STOP | ServiceControlAccept::SHUTDOWN
            } else {
                ServiceControlAccept::empty()
            },
            exit_code: ServiceExitCode::Win32(exit),
            checkpoint: 0,
            wait_hint: Duration::default(),
            process_id: None,
        })
    };

    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;

    report(ServiceState::Running, 0)?;

    let dns = WindowsDnsGateway::new();
    let served = runtime.block_on(serve(
        PIPE_NAME,
        move |operation| execute(&operation, &dns, &WindowsNetwork),
        async {
            let _ = stopped.await;
        },
    ));

    report(ServiceState::Stopped, u32::from(served.is_err()))?;

    Ok(served?)
}
