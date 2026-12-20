use anyhow::{Result, bail};
use nuked_opl3::{Opl3Device, OplRegisterFile};

use crate::audio::no86::{IODelegate, No86};

const SOUNDIMAGE_CMD_TICK: u8 = 0;
const SOUNDIMAGE_CMD_INIT: u8 = 1;
const SOUNDIMAGE_CMD_STOP: u8 = 2;
const SOUNDIMAGE_CMD_SET_TUNE: u8 = 3;
const SOUNDIMAGE_CMD_SET_FX: u8 = 4;

const TIME_PER_TICK_NSEC: u64 = 1000000000 / 70;

pub struct SoundImageAdlib {
    opl3: Opl3Device,

    emulator: No86,
    last_timer_time_musec: u64,

    acc_nsec: u64,
    nsec_per_sample: u64,
}

struct AdLibIODelgate<'a> {
    opl3: &'a mut Opl3Device,
    last_time_musec: &'a mut u64,
}

impl AdLibIODelgate<'_> {
    fn run_opl3(&mut self, time_musec: u64) {
        let delta = time_musec.saturating_sub(*self.last_time_musec);
        *self.last_time_musec = time_musec;

        self.opl3.run(delta as f64);
    }
}

impl IODelegate for AdLibIODelgate<'_> {
    fn read(&mut self, port: u16, time_musec: u64) -> Option<u8> {
        match port {
            0x388 => {
                self.run_opl3(time_musec);
                Some(self.opl3.read_status())
            }
            0x389 => Some(0),
            _ => None,
        }
    }

    fn write(&mut self, port: u16, val: u8, time_musec: u64) -> bool {
        match port {
            0x388 => self
                .opl3
                .write_address(val, OplRegisterFile::Primary)
                .is_ok(),
            0x389 => {
                self.run_opl3(time_musec);
                self.opl3
                    .write_data(val, OplRegisterFile::Primary, true)
                    .is_ok()
            }
            _ => false,
        }
    }
}

impl SoundImageAdlib {
    pub fn new(sound_image: &[u8], sample_rate: u32) -> Result<Self> {
        let opl3 = Opl3Device::new(sample_rate);
        let emulator = No86::new(sound_image)?;
        let nsec_per_sample = 1000000000 / (sample_rate as u64);

        Ok(Self {
            opl3,
            emulator,
            last_timer_time_musec: 0,
            acc_nsec: 0,
            nsec_per_sample,
        })
    }

    pub fn init(&mut self) -> Result<()> {
        if self.run(SOUNDIMAGE_CMD_INIT, 0)? == 0 {
            bail!("soundimage driver failed to initialize")
        }

        Ok(())
    }

    pub fn stop(&mut self) -> Result<()> {
        self.run(SOUNDIMAGE_CMD_STOP, 0)?;
        Ok(())
    }

    pub fn set_tune(&mut self, tune: u8) -> Result<()> {
        self.run(SOUNDIMAGE_CMD_SET_TUNE, tune)?;
        Ok(())
    }

    pub fn set_fx(&mut self, fx: u8) -> Result<()> {
        self.run(SOUNDIMAGE_CMD_SET_FX, fx)?;
        Ok(())
    }

    pub fn tick(&mut self) -> Result<()> {
        self.run(SOUNDIMAGE_CMD_TICK, 0)?;
        Ok(())
    }

    pub fn generate_samples(&mut self, buf: &mut [i16]) -> Result<()> {
        assert!(buf.len() & 0x01 == 0);

        let mut remaining = buf.len();

        while remaining > 0 {
            let samples_to_generate = (2 * TIME_PER_TICK_NSEC
                .saturating_sub(self.acc_nsec)
                .div_ceil(self.nsec_per_sample)
                as usize)
                .min(remaining);

            let next_sample = buf.len() - remaining;
            let last_sample = next_sample + samples_to_generate;

            self.opl3
                .generate_samples(&mut buf[next_sample..last_sample])?;

            remaining -= samples_to_generate;
            self.acc_nsec += self.nsec_per_sample * (samples_to_generate >> 1) as u64;

            while self.acc_nsec >= TIME_PER_TICK_NSEC {
                self.acc_nsec -= TIME_PER_TICK_NSEC;
                self.tick()?;
            }
        }

        Ok(())
    }

    fn run(&mut self, command: u8, arg: u8) -> Result<u8> {
        let mut io_delegate = AdLibIODelgate {
            opl3: &mut self.opl3,
            last_time_musec: &mut self.last_timer_time_musec,
        };

        let state = self.emulator.run(command, arg, &mut io_delegate)?;

        Ok(state.get_greg_lsb(super::no86::GReg::Ax))
    }
}
