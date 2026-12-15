use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::clock::ReplikaId;

/// Penanda unik satu penulisan: (replika, nomor urut penulisan di replika itu).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Dot {
    pub replika: ReplikaId,
    pub urut: u64,
}

/// Himpunan dot yang sudah diketahui sebuah state (causal context).
///
/// Dot yang ada di konteks tetapi tidak ada di penyimpanan nilai berarti penulisan itu sudah
/// ditimpa atau dihapus, sehingga tidak boleh hidup kembali saat join.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct KonteksKausal(BTreeSet<Dot>);

impl KonteksKausal {
    #[must_use]
    pub fn berisi(&self, dot: &Dot) -> bool {
        self.0.contains(dot)
    }

    /// Dot berikutnya untuk `replika`: satu lebih besar dari nomor urut tertinggi yang dikenal.
    #[must_use]
    pub fn dot_berikut(&self, replika: ReplikaId) -> Dot {
        let tertinggi = self
            .0
            .range(
                Dot { replika, urut: 0 }..=Dot {
                    replika,
                    urut: u64::MAX,
                },
            )
            .next_back()
            .map_or(0, |d| d.urut);
        Dot {
            replika,
            urut: tertinggi.saturating_add(1),
        }
    }

    pub fn tambah(&mut self, dot: Dot) {
        self.0.insert(dot);
    }

    pub fn gabung(&mut self, lain: &Self) {
        self.0.extend(lain.0.iter().copied());
    }

    pub fn iter(&self) -> impl Iterator<Item = &Dot> {
        self.0.iter()
    }

    #[must_use]
    pub fn kosong(&self) -> bool {
        self.0.is_empty()
    }
}

impl FromIterator<Dot> for KonteksKausal {
    fn from_iter<T: IntoIterator<Item = Dot>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}

/// Join himpunan dot milik satu nilai sesuai semantik observed-remove:
/// dot bertahan bila dimiliki kedua sisi, atau dimiliki satu sisi dan belum dilihat sisi lain.
pub(crate) fn join_dot(
    milik: &BTreeSet<Dot>,
    konteks_milik: &KonteksKausal,
    lain: &BTreeSet<Dot>,
    konteks_lain: &KonteksKausal,
) -> BTreeSet<Dot> {
    let mut hasil: BTreeSet<Dot> = milik.intersection(lain).copied().collect();
    hasil.extend(milik.iter().filter(|d| !konteks_lain.berisi(d)).copied());
    hasil.extend(lain.iter().filter(|d| !konteks_milik.berisi(d)).copied());
    hasil
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dot_berikut_per_replika() {
        let konteks: KonteksKausal = [
            Dot {
                replika: ReplikaId(1),
                urut: 3,
            },
            Dot {
                replika: ReplikaId(2),
                urut: 9,
            },
        ]
        .into_iter()
        .collect();
        assert_eq!(konteks.dot_berikut(ReplikaId(1)).urut, 4);
        assert_eq!(konteks.dot_berikut(ReplikaId(2)).urut, 10);
        assert_eq!(konteks.dot_berikut(ReplikaId(7)).urut, 1);
    }
}
