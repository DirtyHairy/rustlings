use anyhow::{Result, anyhow, bail};

const SECRET: &[u8] = b"AJHLDHBBCJ";

#[derive(Debug, PartialEq)]
pub struct LevelCode {
    pub index: usize,
    pub percentage: u8,
    pub salt: u8,
}

impl LevelCode {
    #[cfg(test)]
    pub fn new(index: usize, percentage: u8, salt: u8) -> Self {
        Self {
            index,
            percentage,
            salt,
        }
    }

    pub fn decode(code: &str) -> Result<Self> {
        let code_bytes = code.as_bytes();
        if code_bytes.len() != 10 {
            bail!("invalid code: bad length or encoding");
        }

        let mut bytes = [0; 10];
        bytes.clone_from_slice(code_bytes);

        if bytes[9] != checksum(&bytes)? {
            bail!("checksum mismatch");
        }

        let index =
            ((bytes[8].wrapping_sub(SECRET[8]) << 4) | (bytes[7].wrapping_sub(SECRET[7]))) as usize;

        bytes[..7].rotate_left((8 - (index & 0x07)) % 7);

        let salt = ((bytes[0] & 0x02) >> 1)
            | ((bytes[2] & 0x01) << 1)
            | ((bytes[4] & 0x01) << 2)
            | ((bytes[5] & 0x02) << 2);

        let percentage = ((bytes[0] & 0x04) >> 2)
            | ((bytes[1] & 0x01) << 1)
            | ((bytes[2] & 0x02) << 1)
            | ((bytes[3] & 0x02) << 2)
            | ((bytes[4] & 0x08) << 1)
            | ((bytes[5] & 0x04) << 3)
            | ((bytes[6] & 0x01) << 6);

        Ok(Self {
            index,
            percentage,
            salt,
        })
    }

    #[cfg(test)]
    pub fn encode(&self) -> Result<String> {
        code_for_level(self.index, Some(self.percentage), Some(self.salt))
    }
}

fn checksum(bytes: &[u8]) -> Result<u8> {
    Ok((bytes
        .get(..=8)
        .ok_or(anyhow!("not enough data"))?
        .iter()
        .copied()
        .fold(0u8, u8::wrapping_add)
        & 0x0f)
        .wrapping_add(SECRET[9]))
}

pub fn code_for_level(index: usize, percentage: Option<u8>, salt: Option<u8>) -> Result<String> {
    let index = (index & 0xff) as u8;
    let percentage = percentage.unwrap_or(100) & 0x7f;
    let salt = salt.unwrap_or(0) & 0x0f;

    let mut code = [0u8; 10];

    code[0] = ((index & 0x01) << 3) | SECRET[0] | ((salt & 0x01) << 1) | ((percentage & 0x01) << 2);
    code[1] = ((index & 0x02) << 1) | SECRET[1] | ((percentage & 0x02) >> 1);
    code[2] = (index & 0x04) | SECRET[2] | ((percentage & 0x04) >> 1) | ((salt & 0x02) >> 1);
    code[3] = ((index & 0x08) >> 3) | SECRET[3] | ((percentage & 0x08) >> 2);
    code[4] = ((index & 0x10) >> 3) | SECRET[4] | ((percentage & 0x10) >> 1) | ((salt & 0x04) >> 2);

    code[5] = ((index & 0x20) >> 5) | SECRET[5] | ((percentage & 0x20) >> 3) | ((salt & 0x08) >> 2);
    code[6] = ((index & 0xc0) >> 4) | SECRET[6] | ((percentage & 0x40) >> 6);
    code[7] = (index & 0xf).wrapping_add(SECRET[7]);
    code[8] = (index >> 4).wrapping_add(SECRET[8]);

    code[9] = checksum(&code)?;

    code[..7].rotate_right((8 - (index & 0x07) as usize) % 7);

    Ok(str::from_utf8(&code)?.to_owned())
}

#[cfg(test)]
mod test {
    use crate::code::{LevelCode, code_for_level};

    #[test]
    fn encode_code_0() {
        assert_eq!(code_for_level(0, None, None).unwrap(), "CAJJLDLBCS");
    }

    #[test]
    fn encode_code_46() {
        assert_eq!(code_for_level(46, None, None).unwrap(), "MCANNMDPEM");
    }

    #[test]
    fn encode_code_116() {
        assert_eq!(code_for_level(116, None, None).unwrap(), "LFMGAJNFJY");
    }

    #[test]
    fn encode_code_0_100_0() {
        assert_eq!(code_for_level(0, Some(100), Some(0)).unwrap(), "CAJJLDLBCS");
    }

    #[test]
    fn encode_code_46_100_0() {
        assert_eq!(
            code_for_level(46, Some(100), Some(0)).unwrap(),
            "MCANNMDPEM"
        );
    }

    #[test]
    fn encode_code_116_100_0() {
        assert_eq!(
            code_for_level(116, Some(100), Some(0)).unwrap(),
            "LFMGAJNFJY"
        );
    }

    #[test]
    fn encode_code_0_42_0xb() {
        assert_eq!(
            code_for_level(0, Some(42), Some(0xb)).unwrap(),
            "BCKINDNBCX"
        );
    }

    #[test]
    fn encode_code_46_42_0xb() {
        assert_eq!(
            code_for_level(46, Some(42), Some(0xb)).unwrap(),
            "OBCOMODPER"
        );
    }

    #[test]
    fn encode_code_116_42_0xb() {
        assert_eq!(
            code_for_level(116, Some(42), Some(0xb)).unwrap(),
            "NFOFCKMFJN"
        );
    }

    #[test]
    fn decode_code_0_0_0() {
        let code = LevelCode::new(0, 0, 0);

        assert_eq!(
            code,
            LevelCode::decode(code.encode().unwrap().as_str()).unwrap()
        );
    }

    #[test]
    fn decode_code_116_0_0() {
        let code = LevelCode::new(116, 0, 0);

        assert_eq!(
            code,
            LevelCode::decode(code.encode().unwrap().as_str()).unwrap()
        );
    }

    #[test]
    fn decode_code_67_42_0() {
        let code = LevelCode::new(67, 42, 0);

        assert_eq!(
            code,
            LevelCode::decode(code.encode().unwrap().as_str()).unwrap()
        );
    }

    #[test]
    fn decode_code_109_87_13() {
        let code = LevelCode::new(109, 87, 13);

        assert_eq!(
            code,
            LevelCode::decode(code.encode().unwrap().as_str()).unwrap()
        );
    }
}
