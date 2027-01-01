use anyhow::{Context, Result, anyhow};
use windows::{
    Win32::{
        Foundation::{FARPROC, HMODULE},
        System::LibraryLoader::GetProcAddress,
    },
    core::s,
};

type WinFunc = unsafe extern "system" fn() -> isize;

unsafe extern "system" fn stub() -> isize {
    0
}

#[derive(Clone, Copy)]
#[repr(transparent)]
struct WinFuncPtr(WinFunc);

impl WinFuncPtr {
    const STUB: WinFuncPtr = WinFuncPtr(stub);

    const fn new(func: WinFunc) -> Self {
        Self(func)
    }

    #[inline]
    fn from_farproc(farproc: FARPROC) -> Result<Self> {
        farproc.try_into()
    }

    #[inline(always)]
    unsafe fn call(self) -> isize {
        unsafe { (self.0)() }
    }
}

impl TryFrom<FARPROC> for WinFuncPtr {
    type Error = anyhow::Error;

    fn try_from(value: FARPROC) -> Result<Self, Self::Error> {
        let func = value.ok_or(anyhow!("FARPROC returned was a None"))?;
        Ok(Self::new(func))
    }
}

static mut SHARED: Shared = Shared::stub();

#[allow(dead_code)]
struct Shared {
    DllCanUnloadNow: WinFuncPtr,
    DllGetClassObject: WinFuncPtr,
}

#[allow(dead_code)]
impl Shared {
    const fn stub() -> Self {
        Self {
            DllCanUnloadNow: WinFuncPtr::STUB,
            DllGetClassObject: WinFuncPtr::STUB,
        }
    }

    fn new(dll: HMODULE) -> Result<Self> {
        let shared = unsafe {
            Self {
                DllCanUnloadNow: WinFuncPtr::from_farproc(GetProcAddress(
                    dll,
                    s!("DllCanUnloadNow"),
                ))?,
                DllGetClassObject: WinFuncPtr::from_farproc(GetProcAddress(
                    dll,
                    s!("DllGetClassObject"),
                ))?,
            }
        };
        Ok(shared)
    }
}

#[cfg(feature = "dinput")]
mod dinput {
    use super::*;

    static mut DINPUT: Dinput = Dinput::stub();

    pub fn init(dll: HMODULE) -> Result<()> {
        init_shared(dll)?;
        unsafe {
            DINPUT = Dinput::new(dll).context("failed to init Dinput")?;
        }
        Ok(())
    }

    struct Dinput {
        DirectInput8Create: WinFuncPtr,
        DllRegisterServer: WinFuncPtr,
        DllUnregisterServer: WinFuncPtr,
        GetdfDIJoystick: WinFuncPtr,
    }

    impl Dinput {
        const fn stub() -> Self {
            Self {
                DirectInput8Create: WinFuncPtr::STUB,
                DllRegisterServer: WinFuncPtr::STUB,
                DllUnregisterServer: WinFuncPtr::STUB,
                GetdfDIJoystick: WinFuncPtr::STUB,
            }
        }

        fn new(dll: HMODULE) -> Result<Self> {
            let dinput = unsafe {
                Self {
                    DirectInput8Create: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("DirectInput8Create"),
                    ))?,
                    DllRegisterServer: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("DllRegisterServer"),
                    ))?,
                    DllUnregisterServer: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("DllUnregisterServer"),
                    ))?,
                    GetdfDIJoystick: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("GetdfDIJoystick"),
                    ))?,
                }
            };
            Ok(dinput)
        }
    }

    #[unsafe(no_mangle)]
    unsafe extern "system" fn DirectInput8Create() -> isize {
        unsafe { DINPUT.DirectInput8Create.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "system" fn DllRegisterServer() -> isize {
        unsafe { DINPUT.DllRegisterServer.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "system" fn DllUnregisterServer() -> isize {
        unsafe { DINPUT.DllUnregisterServer.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "system" fn GetdfDIJoystick() -> isize {
        unsafe { DINPUT.GetdfDIJoystick.call() }
    }
}

#[cfg(feature = "dsound")]
mod dsound {
    use super::*;

    static mut DSOUND: Dsound = Dsound::stub();

    pub fn init(dll: HMODULE) -> Result<()> {
        init_shared(dll)?;
        unsafe {
            DSOUND = Dsound::new(dll).context("failed to init Dsound")?;
        }
        Ok(())
    }

    struct Dsound {
        DirectSoundCaptureCreate: WinFuncPtr,
        DirectSoundCaptureCreate8: WinFuncPtr,
        DirectSoundCaptureEnumerateA: WinFuncPtr,
        DirectSoundCaptureEnumerateW: WinFuncPtr,
        DirectSoundCreate: WinFuncPtr,
        DirectSoundCreate8: WinFuncPtr,
        DirectSoundEnumerateA: WinFuncPtr,
        DirectSoundEnumerateW: WinFuncPtr,
        DirectSoundFullDuplexCreate: WinFuncPtr,
        GetDeviceID: WinFuncPtr,
    }

    impl Dsound {
        const fn stub() -> Self {
            Self {
                DirectSoundCaptureCreate: WinFuncPtr::STUB,
                DirectSoundCaptureCreate8: WinFuncPtr::STUB,
                DirectSoundCaptureEnumerateA: WinFuncPtr::STUB,
                DirectSoundCaptureEnumerateW: WinFuncPtr::STUB,
                DirectSoundCreate: WinFuncPtr::STUB,
                DirectSoundCreate8: WinFuncPtr::STUB,
                DirectSoundEnumerateA: WinFuncPtr::STUB,
                DirectSoundEnumerateW: WinFuncPtr::STUB,
                DirectSoundFullDuplexCreate: WinFuncPtr::STUB,
                GetDeviceID: WinFuncPtr::STUB,
            }
        }

        fn new(dll: HMODULE) -> Result<Self> {
            let dsound = unsafe {
                Self {
                    DirectSoundCaptureCreate: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("DirectSoundCaptureCreate"),
                    ))?,
                    DirectSoundCaptureCreate8: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("DirectSoundCaptureCreate8"),
                    ))?,
                    DirectSoundCaptureEnumerateA: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("DirectSoundCaptureEnumerateA"),
                    ))?,
                    DirectSoundCaptureEnumerateW: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("DirectSoundCaptureEnumerateW"),
                    ))?,
                    DirectSoundCreate: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("DirectSoundCreate"),
                    ))?,
                    DirectSoundCreate8: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("DirectSoundCreate8"),
                    ))?,
                    DirectSoundEnumerateA: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("DirectSoundEnumerateA"),
                    ))?,
                    DirectSoundEnumerateW: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("DirectSoundEnumerateW"),
                    ))?,
                    DirectSoundFullDuplexCreate: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("DirectSoundFullDuplexCreate"),
                    ))?,
                    GetDeviceID: WinFuncPtr::from_farproc(GetProcAddress(dll, s!("GetDeviceID")))?,
                }
            };
            Ok(dsound)
        }
    }

    #[unsafe(no_mangle)]
    unsafe extern "C" fn DirectSoundCaptureCreate() -> isize {
        unsafe { DSOUND.DirectSoundCaptureCreate.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn DirectSoundCaptureCreate8() -> isize {
        unsafe { DSOUND.DirectSoundCaptureCreate8.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn DirectSoundCaptureEnumerateA() -> isize {
        unsafe { DSOUND.DirectSoundCaptureEnumerateA.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn DirectSoundCaptureEnumerateW() -> isize {
        unsafe { DSOUND.DirectSoundCaptureEnumerateW.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn DirectSoundCreate() -> isize {
        unsafe { DSOUND.DirectSoundCreate.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn DirectSoundCreate8() -> isize {
        unsafe { DSOUND.DirectSoundCreate8.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn DirectSoundEnumerateA() -> isize {
        unsafe { DSOUND.DirectSoundEnumerateA.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn DirectSoundEnumerateW() -> isize {
        unsafe { DSOUND.DirectSoundEnumerateW.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn DirectSoundFullDuplexCreate() -> isize {
        unsafe { DSOUND.DirectSoundFullDuplexCreate.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn GetDeviceID() -> isize {
        unsafe { DSOUND.GetDeviceID.call() }
    }
}

#[cfg(feature = "version")]
mod version {
    use super::*;

    static mut VERSION: Version = Version::stub();

    pub fn init(dll: HMODULE) -> Result<()> {
        unsafe {
            VERSION = Version::new(dll).context("failed to init Version")?;
        }
        Ok(())
    }

    struct Version {
        GetFileVersionInfoA: WinFuncPtr,
        GetFileVersionInfoByHandle: WinFuncPtr,
        GetFileVersionInfoExA: WinFuncPtr,
        GetFileVersionInfoExW: WinFuncPtr,
        GetFileVersionInfoSizeA: WinFuncPtr,
        GetFileVersionInfoSizeExA: WinFuncPtr,
        GetFileVersionInfoSizeExW: WinFuncPtr,
        GetFileVersionInfoSizeW: WinFuncPtr,
        GetFileVersionInfoW: WinFuncPtr,
        VerFindFileA: WinFuncPtr,
        VerFindFileW: WinFuncPtr,
        VerInstallFileA: WinFuncPtr,
        VerInstallFileW: WinFuncPtr,
        VerLanguageNameA: WinFuncPtr,
        VerLanguageNameW: WinFuncPtr,
        VerQueryValueA: WinFuncPtr,
        VerQueryValueW: WinFuncPtr,
    }

    impl Version {
        const fn stub() -> Self {
            Self {
                GetFileVersionInfoA: WinFuncPtr::STUB,
                GetFileVersionInfoByHandle: WinFuncPtr::STUB,
                GetFileVersionInfoExA: WinFuncPtr::STUB,
                GetFileVersionInfoExW: WinFuncPtr::STUB,
                GetFileVersionInfoSizeA: WinFuncPtr::STUB,
                GetFileVersionInfoSizeExA: WinFuncPtr::STUB,
                GetFileVersionInfoSizeExW: WinFuncPtr::STUB,
                GetFileVersionInfoSizeW: WinFuncPtr::STUB,
                GetFileVersionInfoW: WinFuncPtr::STUB,
                VerFindFileA: WinFuncPtr::STUB,
                VerFindFileW: WinFuncPtr::STUB,
                VerInstallFileA: WinFuncPtr::STUB,
                VerInstallFileW: WinFuncPtr::STUB,
                VerLanguageNameA: WinFuncPtr::STUB,
                VerLanguageNameW: WinFuncPtr::STUB,
                VerQueryValueA: WinFuncPtr::STUB,
                VerQueryValueW: WinFuncPtr::STUB,
            }
        }

        fn new(dll: HMODULE) -> Result<Self> {
            let version = unsafe {
                Self {
                    GetFileVersionInfoA: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("GetFileVersionInfoA"),
                    ))?,
                    GetFileVersionInfoByHandle: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("GetFileVersionInfoByHandle"),
                    ))?,
                    GetFileVersionInfoExA: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("GetFileVersionInfoExA"),
                    ))?,
                    GetFileVersionInfoExW: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("GetFileVersionInfoExW"),
                    ))?,
                    GetFileVersionInfoSizeA: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("GetFileVersionInfoSizeA"),
                    ))?,
                    GetFileVersionInfoSizeExA: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("GetFileVersionInfoSizeExA"),
                    ))?,
                    GetFileVersionInfoSizeExW: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("GetFileVersionInfoSizeExW"),
                    ))?,
                    GetFileVersionInfoSizeW: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("GetFileVersionInfoSizeW"),
                    ))?,
                    GetFileVersionInfoW: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("GetFileVersionInfoW"),
                    ))?,
                    VerFindFileA: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("VerFindFileA"),
                    ))?,
                    VerFindFileW: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("VerFindFileW"),
                    ))?,
                    VerInstallFileA: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("VerInstallFileA"),
                    ))?,
                    VerInstallFileW: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("VerInstallFileW"),
                    ))?,
                    VerLanguageNameA: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("VerLanguageNameA"),
                    ))?,
                    VerLanguageNameW: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("VerLanguageNameW"),
                    ))?,
                    VerQueryValueA: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("VerQueryValueA"),
                    ))?,
                    VerQueryValueW: WinFuncPtr::from_farproc(GetProcAddress(
                        dll,
                        s!("VerQueryValueW"),
                    ))?,
                }
            };
            Ok(version)
        }
    }

    #[unsafe(no_mangle)]
    unsafe extern "system" fn GetFileVersionInfoA() -> isize {
        unsafe { VERSION.GetFileVersionInfoA.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "system" fn GetFileVersionInfoByHandle() -> isize {
        unsafe { VERSION.GetFileVersionInfoByHandle.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "system" fn GetFileVersionInfoExA() -> isize {
        unsafe { VERSION.GetFileVersionInfoExA.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "system" fn GetFileVersionInfoExW() -> isize {
        unsafe { VERSION.GetFileVersionInfoExW.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "system" fn GetFileVersionInfoSizeA() -> isize {
        unsafe { VERSION.GetFileVersionInfoSizeA.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "system" fn GetFileVersionInfoSizeExA() -> isize {
        unsafe { VERSION.GetFileVersionInfoSizeExA.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "system" fn GetFileVersionInfoSizeExW() -> isize {
        unsafe { VERSION.GetFileVersionInfoSizeExW.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "system" fn GetFileVersionInfoSizeW() -> isize {
        unsafe { VERSION.GetFileVersionInfoSizeW.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "system" fn GetFileVersionInfoW() -> isize {
        unsafe { VERSION.GetFileVersionInfoW.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "system" fn VerFindFileA() -> isize {
        unsafe { VERSION.VerFindFileA.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "system" fn VerFindFileW() -> isize {
        unsafe { VERSION.VerFindFileW.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "system" fn VerInstallFileA() -> isize {
        unsafe { VERSION.VerInstallFileA.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "system" fn VerInstallFileW() -> isize {
        unsafe { VERSION.VerInstallFileW.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "system" fn VerLanguageNameA() -> isize {
        unsafe { VERSION.VerLanguageNameA.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "system" fn VerLanguageNameW() -> isize {
        unsafe { VERSION.VerLanguageNameW.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "system" fn VerQueryValueA() -> isize {
        unsafe { VERSION.VerQueryValueA.call() }
    }
    #[unsafe(no_mangle)]
    unsafe extern "system" fn VerQueryValueW() -> isize {
        unsafe { VERSION.VerQueryValueW.call() }
    }
}

// Shared

#[unsafe(no_mangle)]
fn DllCanUnloadNow() -> isize {
    unsafe { SHARED.DllCanUnloadNow.call() }
}
#[unsafe(no_mangle)]
fn DllGetClassObject() -> isize {
    unsafe { SHARED.DllGetClassObject.call() }
}

#[allow(dead_code)]
fn init_shared(dll: HMODULE) -> Result<()> {
    unsafe { SHARED = Shared::new(dll).context("failed to initialize Shared")? };
    Ok(())
}

#[cfg(feature = "dinput")]
pub fn init(dll: HMODULE) -> Result<()> {
    dinput::init(dll)
}

#[cfg(feature = "dsound")]
pub fn init(dll: HMODULE) -> Result<()> {
    dsound::init(dll)
}

#[cfg(feature = "version")]
pub fn init(dll: HMODULE) -> Result<()> {
    version::init(dll)
}
