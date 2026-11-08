use clap::{Arg, ArgAction, command};
use std::env;
use std::ffi::c_void;
use std::sync::{Condvar, LazyLock, Mutex};
use std::thread;
use std::time::Duration;
use windows::Win32::Foundation::{ERROR_CALL_NOT_IMPLEMENTED, NO_ERROR};
use windows::Win32::System::Services::{
    CloseServiceHandle, CreateServiceW, DeleteService, OpenSCManagerW, OpenServiceW,
    RegisterServiceCtrlHandlerExW, SC_HANDLE, SC_MANAGER_CONNECT, SC_MANAGER_CREATE_SERVICE,
    SERVICE_ACCEPT_STOP, SERVICE_AUTO_START, SERVICE_CONTROL_STOP, SERVICE_ERROR_IGNORE,
    SERVICE_RUNNING, SERVICE_START_PENDING, SERVICE_STATUS, SERVICE_STATUS_CURRENT_STATE,
    SERVICE_STATUS_HANDLE, SERVICE_STOPPED, SERVICE_TABLE_ENTRYW, SERVICE_WIN32_OWN_PROCESS,
    SetServiceStatus, StartServiceCtrlDispatcherW,
};
use windows::core::{Error, HSTRING, PCWSTR, PWSTR};

const INSTALL: &str = "install";
const UNINSTALL: &str = "uninstall";

const SERVICE_NAME: &str = "ServiceName";
const SERVICE_DISPLAY: &str = "Service Display Name";

const SERVICE_ACCESS_DELETE: u32 = 0x10000;

static SHUTDOWN_REQUEST: LazyLock<Condvar> = LazyLock::new(Condvar::new);

fn main() -> Result<(), Error> {
    let cmd = command!()
        .arg(
            Arg::new(INSTALL)
                .short('i')
                .long("install")
                .action(ArgAction::SetTrue)
                .exclusive(true),
        )
        .arg(
            Arg::new(UNINSTALL)
                .short('u')
                .long("uninstall")
                .action(ArgAction::SetTrue)
                .exclusive(true),
        )
        .get_matches();

    if cmd.get_flag(INSTALL) {
        install()?;
        return Ok(());
    }

    if cmd.get_flag(UNINSTALL) {
        uninstall()?;
        return Ok(());
    }

    run()?;
    Ok(())
}

fn install() -> Result<(), Error> {
    let abspath = env::current_exe().unwrap();

    // https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nf-winsvc-openscmanagerw
    let manager = unsafe { OpenSCManagerW(None, None, SC_MANAGER_CREATE_SERVICE)? };
    let mg_handle = ScHandle(manager);

    // https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nf-winsvc-createservicew
    let service = unsafe {
        CreateServiceW(
            mg_handle.0,
            &HSTRING::from(SERVICE_NAME),
            &HSTRING::from(SERVICE_DISPLAY),
            0,
            SERVICE_WIN32_OWN_PROCESS,
            SERVICE_AUTO_START,
            SERVICE_ERROR_IGNORE,
            &HSTRING::from(abspath.to_str().unwrap()),
            None,
            None,
            None,
            None,
            None,
        )?
    };
    let _svc_handle = ScHandle(service);

    Ok(())
}

fn uninstall() -> Result<(), Error> {
    // https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nf-winsvc-openscmanagerw
    let manager = unsafe { OpenSCManagerW(None, None, SC_MANAGER_CONNECT)? };
    let mg_handle = ScHandle(manager);

    // https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nf-winsvc-openservicew
    let service = unsafe {
        OpenServiceW(
            mg_handle.0,
            &HSTRING::from(SERVICE_NAME),
            SERVICE_ACCESS_DELETE,
        )?
    };
    let svc_handle = ScHandle(service);

    // https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nf-winsvc-deleteservice
    unsafe { DeleteService(svc_handle.0)? };

    Ok(())
}

fn run() -> Result<(), Error> {
    let service_name = PCWSTR::from_raw(HSTRING::from(SERVICE_NAME).as_ptr());
    let tables = [SERVICE_TABLE_ENTRYW {
        lpServiceName: PWSTR(service_name.0 as *mut u16),
        lpServiceProc: Some(service_main),
    }];

    // https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nf-winsvc-startservicectrldispatcherw
    unsafe { StartServiceCtrlDispatcherW(tables.as_ptr())? };

    Ok(())
}

unsafe extern "system" fn service_main(_argc: u32, _argv: *mut PWSTR) {
    // https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nf-winsvc-registerservicectrlhandlerexw
    let sts = register_service().unwrap();

    report_status(sts, SERVICE_START_PENDING).unwrap();

    thread::sleep(Duration::from_secs(5));

    report_status(sts, SERVICE_RUNNING).unwrap();

    let b = Mutex::new(false);
    let _b = SHUTDOWN_REQUEST.wait(b.lock().unwrap()).unwrap();

    report_status(sts, SERVICE_STOPPED).unwrap();
}

fn register_service() -> Result<SERVICE_STATUS_HANDLE, Error> {
    // https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nf-winsvc-registerservicectrlhandlerexw
    let sts = unsafe {
        RegisterServiceCtrlHandlerExW(&HSTRING::from(SERVICE_NAME), Some(handler), None)?
    };

    Ok(sts)
}

fn report_status(
    handle: SERVICE_STATUS_HANDLE,
    state: SERVICE_STATUS_CURRENT_STATE,
) -> Result<(), Error> {
    let status = SERVICE_STATUS {
        dwServiceType: SERVICE_WIN32_OWN_PROCESS,
        dwCurrentState: state,
        dwControlsAccepted: SERVICE_ACCEPT_STOP,
        dwWin32ExitCode: 0,
        dwServiceSpecificExitCode: 0,
        dwCheckPoint: 0,
        dwWaitHint: 0,
    };

    // https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nf-winsvc-setservicestatus
    unsafe { SetServiceStatus(handle, &status)? };

    Ok(())
}

unsafe extern "system" fn handler(
    control: u32,
    _eventtype: u32,
    _eventdata: *mut c_void,
    _context: *mut c_void,
) -> u32 {
    match control {
        SERVICE_CONTROL_STOP => {
            SHUTDOWN_REQUEST.notify_one();
            NO_ERROR.0
        }
        _ => ERROR_CALL_NOT_IMPLEMENTED.0,
    }
}

// -----------------------------------------------------------------------------------------------

struct ScHandle(SC_HANDLE);

impl Drop for ScHandle {
    fn drop(&mut self) {
        // https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nf-winsvc-closeservicehandle
        unsafe { CloseServiceHandle(self.0).unwrap() };
    }
}
