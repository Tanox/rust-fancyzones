//! 语义化版本解析与比较（支持 `v` 前缀与 `-prerelease` 后缀）。

use std::cmp::Ordering;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    pub pre: Option<String>,
}

impl Version {
    pub fn parse(text: &str) -> Option<Self> {
        let s = text.trim().trim_start_matches(['v', 'V']);
        let (core, pre) = match s.split_once('-') {
            Some((c, p)) => (
                c,
                if p.is_empty() {
                    None
                } else {
                    Some(p.to_string())
                },
            ),
            None => (s, None),
        };
        let mut parts = core.split('.');
        let major = parts.next()?.parse::<u32>().ok()?;
        let minor = parts.next()?.parse::<u32>().ok()?;
        let patch = parts.next()?.parse::<u32>().ok()?;
        if parts.next().is_some() {
            return None;
        }
        Some(Self {
            major,
            minor,
            patch,
            pre,
        })
    }

    pub fn current() -> Self {
        Self::parse(env!("CARGO_PKG_VERSION")).expect("Cargo.toml 版本号必须为 x.y.z")
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if let Some(pre) = &self.pre {
            write!(f, "-{pre}")?;
        }
        Ok(())
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then_with(|| match (&self.pre, &other.pre) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(a), Some(b)) => a.cmp(b),
            })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Version {
        Version::parse(s).unwrap()
    }

    #[test]
    fn parses_with_optional_v_prefix() {
        assert_eq!(v("2.0.23").to_string(), "2.0.23");
        let with_v = v("v2.0.23");
        assert_eq!(with_v.major, 2);
        assert_eq!(with_v.minor, 0);
        assert_eq!(with_v.patch, 23);
        assert_eq!(v("1.2.3-beta.1").pre.as_deref(), Some("beta.1"));
        assert!(Version::parse("2.0").is_none());
        assert!(Version::parse("abc").is_none());
        assert!(Version::parse("1.2.3.4").is_none());
    }

    #[test]
    fn orders_versions() {
        assert!(v("2.0.24") > v("2.0.23"));
        assert!(v("2.1.0") > v("2.0.99"));
        assert_eq!(v("v2.0.23"), v("2.0.23"));
        assert!(v("2.0.24") > v("2.0.24-rc.1"));
        assert!(!(v("2.0.23") > v("2.0.23")));
    }
}
