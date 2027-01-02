//! One request and response per connection to the tray, within one Windows logon.
use super::*;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use windows_sys::Win32::{
    Foundation::ERROR_PIPE_CONNECTED,
    Security::{GetTokenInformation, TOKEN_QUERY, TOKEN_STATISTICS, TokenStatistics},
    Storage::FileSystem::PIPE_ACCESS_DUPLEX,
    System::{
        Pipes::{ConnectNamedPipe, CreateNamedPipeW, GetNamedPipeClientProcessId, PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_MESSAGE},
        Threading::{OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION},
    },
};

const TIMEOUT: Option<Duration> = Some(Duration::from_secs(5));

// AuthenticationId identifies the logon, including when several users share a machine.
fn logon(pid: u32) -> io::Result<u64> {
    // SAFETY: checked process and token handles are owned until the query completes.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return Err(io::Error::last_os_error());
        }
        let process = OwnedHandle::from_raw_handle(process);
        let mut token = ptr::null_mut();
        if OpenProcessToken(process.as_raw_handle(), TOKEN_QUERY, &mut token) == 0 {
            return Err(io::Error::last_os_error());
        }
        let token = OwnedHandle::from_raw_handle(token);
        let mut stats = TOKEN_STATISTICS::default();
        let mut len = 0;
        if GetTokenInformation(
            token.as_raw_handle(),
            TokenStatistics,
            (&raw mut stats).cast(),
            size_of::<TOKEN_STATISTICS>() as u32,
            &mut len,
        ) == 0
        {
            return Err(io::Error::last_os_error());
        }
        let id = stats.AuthenticationId;
        Ok((id.HighPart as u64) << 32 | u64::from(id.LowPart))
    }
}

fn name(id: u64) -> String {
    format!("WPods.Tray.v1.{id:x}")
}

pub fn request(message: &[u8]) -> io::Result<Vec<u8>> {
    let id = logon(std::process::id())?;
    let pipe = Pipe::connect_checked(&name(id), |pid| logon(pid).ok() == Some(id))?;
    pipe.write_within(message, TIMEOUT)?;
    pipe.read(TIMEOUT)?.ok_or_else(|| io::ErrorKind::TimedOut.into())
}

fn listener(path: &[u16]) -> io::Result<Pipe> {
    let cancelled = Event::new()?;
    // SAFETY: NUL-terminated path, process default security descriptor, owned by Pipe.
    let handle = unsafe {
        CreateNamedPipeW(
            path.as_ptr(),
            PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED,
            PIPE_TYPE_MESSAGE | PIPE_READMODE_MESSAGE | PIPE_REJECT_REMOTE_CLIENTS,
            windows_sys::Win32::System::Pipes::PIPE_UNLIMITED_INSTANCES,
            65536,
            4096,
            0,
            ptr::null(),
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    Ok(Pipe { handle, cancelled })
}

fn exchange(pipe: &Pipe, id: u64, respond: &impl Fn(&[u8]) -> Vec<u8>) -> io::Result<()> {
    let mut pid = 0;
    // SAFETY: connected server handle and writable process ID.
    if unsafe { GetNamedPipeClientProcessId(pipe.handle, &mut pid) } == 0 || logon(pid)? != id {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    // A request fits in one chunk. Reject oversized messages before parsing them.
    let mut buffer = [0u8; 4096];
    // SAFETY: io waits for completion or cancellation before releasing the buffer.
    let read =
        pipe.io(TIMEOUT, |ov| unsafe { ReadFile(pipe.handle, buffer.as_mut_ptr(), buffer.len() as u32, ptr::null_mut(), ov) })?;
    if let Io::Done(n) = read {
        pipe.write_within(&respond(&buffer[..n]), TIMEOUT)?;
    }
    Ok(())
}

/// Run on a dedicated thread. Keep a second instance ready while handling a request.
pub fn serve(respond: impl Fn(&[u8]) -> Vec<u8>) -> io::Result<()> {
    let id = logon(std::process::id())?;
    let path = wide(&format!(r"\\.\pipe\{}", name(id)));
    let mut next = listener(&path)?;
    loop {
        let pipe = next;
        // SAFETY: io keeps the OVERLAPPED alive until the connection completes.
        if let Err(e) = pipe.io(None, |ov| unsafe { ConnectNamedPipe(pipe.handle, ov) })
            && e.raw_os_error() != Some(ERROR_PIPE_CONNECTED as i32)
        {
            log::debug!("tray accept: {e}");
            next = listener(&path)?;
            continue;
        }
        next = listener(&path)?;
        if let Err(e) = exchange(&pipe, id, &respond) {
            log::debug!("tray request: {e}");
        }
    }
}
