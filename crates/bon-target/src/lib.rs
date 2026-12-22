#![allow(unused)]

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum TargetOs
{
    Windows,
    Linux,
    MacOs,
    Android,
    Ios,
    Wasm,
    None,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum TargetCpu
{
    X64,
    Arm64,
    X86,
    Arm,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum TargetAbi
{
    Gnu,
    Unknown,
}

#[derive(Debug, Copy, Clone)]
pub struct Target
{
    os: TargetOs,
    cpu: TargetCpu,
    abi: TargetAbi,
}

pub fn os_from_str(s: &str) -> Option<TargetOs> {
    match s {
        "linux"    => Some(TargetOs::Linux),
        "windows"  => Some(TargetOs::Windows),
        _ => todo!(),
    }
}

pub fn cpu_from_str(s: &str) -> Option<TargetCpu> {
    match s {
        "x86_64" | "x86"   => Some(TargetCpu::X86),
        _ => todo!("{s}"),
    }
}

pub fn abi_from_str(s: &str) -> Option<TargetAbi> {
    match s {
        "gnu"  => Some(TargetAbi::Gnu),
        _ => None,
    }
}

#[derive(Debug, thiserror::Error)]
pub enum TargetError
{
    #[error("unknown os `{0}`")]
    UnknownOs(String),
    #[error("unknown cpu `{0}`")]
    UnknownCpu(String),
    #[error("unknown abi `{0}`")]
    UnknownAbi(String),
    #[error("bad triple `{0}`")]
    BadTriple(String),
}

impl Target
{
    pub fn new(os: TargetOs, cpu: TargetCpu, abi: TargetAbi) -> Self
    {
        Target{os, cpu, abi}
    }

    // Returns a Target built from a triple string. e.g `x86_64-unknown-linux-gnu`
    pub fn from_triple(triple: &str) -> Result<Target, TargetError>
    {
        let parts = triple.split("-").collect::<Vec<&str>>();

        match parts[..] {
            [_arch, _os, _abi] => todo!(),
            [arch, vendor, os, abi] => {
                return Ok(Target::new(
                    os_from_str(os).ok_or(TargetError::UnknownOs(os.to_string()))?,
                    cpu_from_str(arch).ok_or(TargetError::UnknownCpu(arch.to_string()))?,
                    abi_from_str(abi).ok_or(TargetError::UnknownAbi(abi.to_string()))?,
                ));
            },
            _ => return Err(TargetError::BadTriple(triple.to_string())),
        }
    }
}
