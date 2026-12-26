//! Read the controller SMART / Health Information log via Windows storage queries.
//! See https://learn.microsoft.com/windows/win32/fileio/working-with-nvme-devices
use serde::{Deserialize, Serialize};
use std::{
    fs::{File, OpenOptions},
    os::windows::{fs::OpenOptionsExt, io::AsRawHandle},
};
use windows_sys::Win32::{
    Storage::FileSystem::{BusTypeNvme, FILE_SHARE_READ, FILE_SHARE_WRITE},
    System::{IO::DeviceIoControl, Ioctl::*},
};

#[derive(Serialize, Deserialize)]
pub struct Drive {
    pub number: u32,
    pub(crate) model: String,
    pub(crate) volumes: Vec<String>,
    pub(crate) smart: Smart,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Smart {
    pub(crate) endurance_used_percent: u8,
    pub(crate) available_spare_percent: u8,
    pub(crate) spare_threshold_percent: u8,
    pub(crate) critical_warning: u8,
    temperature_c: Option<i32>,
    data_units_written: u128,
    pub(crate) power_on_hours: u128,
    pub(crate) media_errors: u128,
}

impl Drive {
    pub fn print(&self, full: bool) {
        let s = &self.smart;
        let warnings = if s.critical_warning == 0 {
            "no critical warnings".to_owned()
        } else {
            format!("CRITICAL WARNING {:#04x}", s.critical_warning)
        };
        println!(
            "NVMe SMART ({}) · {}% endurance used · {} media errors · {warnings}",
            self.volumes.join(" "),
            s.endurance_used_percent,
            s.media_errors
        );
        if full {
            println!(
                "Disk {} · {} · {} power-on hours · {:.1} TB written",
                self.number,
                self.model,
                s.power_on_hours,
                s.data_units_written as f64 * 512000.0 / 1e12
            );
            print!(
                "Spare capacity: {}% (threshold {}%)",
                s.available_spare_percent, s.spare_threshold_percent
            );
            if let Some(temp) = s.temperature_c {
                print!(" · {temp} °C");
            }
            println!();
        }
    }
}

pub fn read(volumes: &[super::Volume]) -> Vec<Drive> {
    let mut drives: Vec<Drive> = Vec::new();
    for volume in volumes {
        let label = volume.label();
        if !matches!(label.as_bytes(), [b'A'..=b'Z' | b'a'..=b'z', b':']) {
            continue;
        }
        // Zero desired access permits metadata queries without raw disk read/write access.
        let Ok(file) = OpenOptions::new()
            .access_mode(0)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .open(format!(r"\\.\{label}"))
        else {
            continue;
        };
        let Some(number) = query(&file, IOCTL_STORAGE_GET_DEVICE_NUMBER, &[])
            .and_then(|data| field(&data, 4))
            .filter(|n| *n != u32::MAX)
        else {
            continue;
        };
        if let Some(drive) = drives.iter_mut().find(|d| d.number == number) {
            drive.volumes.push(label.to_owned());
        } else if let Some((model, smart)) = probe(&file) {
            drives.push(Drive {
                number,
                model,
                volumes: vec![label.to_owned()],
                smart,
            });
        }
    }
    drives
}

fn query(file: &File, code: u32, input: &[u8]) -> Option<Vec<u8>> {
    let mut out = vec![0u8; 4096];
    let mut len = 0;
    let ptr = if input.is_empty() {
        std::ptr::null()
    } else {
        input.as_ptr().cast()
    };
    // SAFETY: the open handle and both buffers live through this synchronous call.
    // Their exact byte lengths are supplied, with no overlapping input and output.
    let ok = unsafe {
        DeviceIoControl(
            file.as_raw_handle(),
            code,
            ptr,
            input.len() as u32,
            out.as_mut_ptr().cast(),
            out.len() as u32,
            &mut len,
            std::ptr::null_mut(),
        )
    };
    if ok == 0 || len as usize > out.len() {
        return None;
    }
    out.truncate(len as usize);
    Some(out)
}

fn field(data: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        data.get(offset..offset + 4)?.try_into().ok()?,
    ))
}

const LOG_SIZE: usize = 512;
const HEADER: usize = size_of::<STORAGE_PROTOCOL_DATA_DESCRIPTOR>();
const PROTOCOL: usize = size_of::<STORAGE_PROTOCOL_SPECIFIC_DATA>();

fn probe(file: &File) -> Option<(String, Smart)> {
    let mut request = [0u8; HEADER + LOG_SIZE];
    // STORAGE_DEVICE_DESCRIPTOR supplies both the bus type and product ID.
    let info = query(file, IOCTL_STORAGE_QUERY_PROPERTY, &request[..12])?;
    if field(&info, 28)? != BusTypeNvme as u32 {
        return None;
    }
    let product = field(&info, 16)? as usize;
    let model = info
        .get(product..)
        .filter(|_| product > 0)
        .and_then(|p| p.split(|b| *b == 0).next())
        .and_then(|p| std::str::from_utf8(p).ok())
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.contains(char::is_control))
        .unwrap_or("NVMe")
        .to_owned();

    // STORAGE_PROPERTY_QUERY followed by STORAGE_PROTOCOL_SPECIFIC_DATA.
    let words = [
        StorageDeviceProtocolSpecificProperty as u32,
        PropertyStandardQuery as u32,
        ProtocolTypeNvme as u32,
        NVMeDataTypeLogPage as u32,
        2,
        0,
        PROTOCOL as u32,
        LOG_SIZE as u32,
    ];
    for (bytes, value) in request.chunks_exact_mut(4).zip(words) {
        bytes.copy_from_slice(&value.to_le_bytes());
    }
    let data = query(file, IOCTL_STORAGE_QUERY_PROPERTY, &request)?;
    Some((model, parse(&data)?))
}

fn parse(data: &[u8]) -> Option<Smart> {
    if field(data, 0)? != HEADER as u32
        || field(data, 4)? != HEADER as u32
        || field(data, 8)? != ProtocolTypeNvme as u32
        || field(data, 12)? != NVMeDataTypeLogPage as u32
        || field(data, 16)? != 2
        || field(data, 28)? < LOG_SIZE as u32
    {
        return None;
    }
    let offset = field(data, 24)? as usize;
    if offset < PROTOCOL {
        return None;
    }
    // ProtocolDataOffset is relative to ProtocolSpecificData, not the descriptor.
    let log = data.get(8usize.checked_add(offset)?..)?.get(..LOG_SIZE)?;
    if log.iter().all(|b| *b == 0) || log[3] > 100 || log[4] > 100 {
        return None;
    }
    let kelvin = u16::from_le_bytes([log[1], log[2]]);
    let counter = |start: usize| u128::from_le_bytes(log[start..start + 16].try_into().unwrap());
    Some(Smart {
        critical_warning: log[0],
        temperature_c: (!matches!(kelvin, 0 | u16::MAX)).then(|| i32::from(kelvin) - 273),
        available_spare_percent: log[3],
        spare_threshold_percent: log[4],
        endurance_used_percent: log[5],
        data_units_written: counter(48),
        power_on_hours: counter(128),
        media_errors: counter(160),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn response() -> Vec<u8> {
        let mut data = vec![0; 560];
        for (bytes, x) in data
            .chunks_exact_mut(4)
            .zip([48u32, 48, 3, 2, 2, 0, 40, 512])
        {
            bytes.copy_from_slice(&x.to_le_bytes());
        }
        data
    }
    #[test]
    fn rejects_empty_truncated_and_invalid_descriptors() {
        let mut data = response();
        assert!(parse(&data).is_none());
        data[51] = 100;
        assert!(parse(&data[..559]).is_none());
        data[24] = 0;
        assert!(parse(&data).is_none());
    }
    #[test]
    fn decodes_zero_wear_over_limit_and_wide_counters() {
        let mut data = response();
        let log = &mut data[48..];
        log[..6].copy_from_slice(&[4, 63, 1, 100, 10, 0]);
        log[48] = 27;
        log[128..130].copy_from_slice(&1234u16.to_le_bytes());
        log[168] = 1;
        let s = parse(&data).unwrap();
        assert_eq!(s.endurance_used_percent, 0);
        assert_eq!(s.temperature_c, Some(46));
        assert_eq!(s.critical_warning, 4);
        assert_eq!(s.data_units_written, 27);
        assert_eq!(s.power_on_hours, 1234);
        assert_eq!(s.media_errors, 1u128 << 64);
        data[53] = 101;
        assert_eq!(parse(&data).unwrap().endurance_used_percent, 101);
    }
}
