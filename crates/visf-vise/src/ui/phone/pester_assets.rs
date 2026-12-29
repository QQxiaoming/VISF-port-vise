//! Embedded PNG portrait assets for the Pester profile roster.
//!
//! Generated from the reviewed Pester PNG set; keep file order aligned with
//! `PESTER_PROFILES`.
//!

pub(crate) const PESTER_PROFILE_PNGS: [&[u8]; 50] = [
    include_bytes!("../../../../../assets/pester/01_D89CEA28CDE78996.png"),
    include_bytes!("../../../../../assets/pester/02_E420B45DECA66029.png"),
    include_bytes!("../../../../../assets/pester/03_580851F8DC99DBC6.png"),
    include_bytes!("../../../../../assets/pester/04_7B4B5D72D4B7AABB.png"),
    include_bytes!("../../../../../assets/pester/05_6C673BEB519B2C94.png"),
    include_bytes!("../../../../../assets/pester/06_552989EC0CD7B4E1.png"),
    include_bytes!("../../../../../assets/pester/07_8EDBD76DD2D8E9B1.png"),
    include_bytes!("../../../../../assets/pester/08_7C89B210A118526F.png"),
    include_bytes!("../../../../../assets/pester/09_344C26D60C4DD8C4.png"),
    include_bytes!("../../../../../assets/pester/10_615401C95FF41D95.png"),
    include_bytes!("../../../../../assets/pester/11_B069D4A04439FDCC.png"),
    include_bytes!("../../../../../assets/pester/12_A9485BBCAA19490C.png"),
    include_bytes!("../../../../../assets/pester/13_B34B5315DA678F4F.png"),
    include_bytes!("../../../../../assets/pester/14_CA246EE929D89486.png"),
    include_bytes!("../../../../../assets/pester/15_15619556266A4D66.png"),
    include_bytes!("../../../../../assets/pester/16_2E0410DC39D43C86.png"),
    include_bytes!("../../../../../assets/pester/17_53DBCCF2E741743B.png"),
    include_bytes!("../../../../../assets/pester/18_39EF4D2FDFF980E8.png"),
    include_bytes!("../../../../../assets/pester/19_18CA296F941CDE1A.png"),
    include_bytes!("../../../../../assets/pester/20_2BAA4EE4A7F5D3AA.png"),
    include_bytes!("../../../../../assets/pester/23_A5C57DDB6B93653A.png"),
    include_bytes!("../../../../../assets/pester/24_FE23023039B287AF.png"),
    include_bytes!("../../../../../assets/pester/25_864E55B363A21B40.png"),
    include_bytes!("../../../../../assets/pester/26_4B9F152599F6C578.png"),
    include_bytes!("../../../../../assets/pester/27_492CD223C8B914B4.png"),
    include_bytes!("../../../../../assets/pester/28_183C6E1B99412E0E.png"),
    include_bytes!("../../../../../assets/pester/29_9C7B08E81A424BC8.png"),
    include_bytes!("../../../../../assets/pester/30_DFDBE0B34ED82619.png"),
    include_bytes!("../../../../../assets/pester/31_A0786BB795BE096F.png"),
    include_bytes!("../../../../../assets/pester/32_CC954C68C41C4573.png"),
    include_bytes!("../../../../../assets/pester/33_4492873F90DF2AD7.png"),
    include_bytes!("../../../../../assets/pester/34_22EE5F01355D6A04.png"),
    include_bytes!("../../../../../assets/pester/35_3AD0CA8CC3AD8758.png"),
    include_bytes!("../../../../../assets/pester/36_0DC7813B3F1236F5.png"),
    include_bytes!("../../../../../assets/pester/37_9458C05998BA23C1.png"),
    include_bytes!("../../../../../assets/pester/38_E36313D0B55D918E.png"),
    include_bytes!("../../../../../assets/pester/39_5D8D36586AEDD93F.png"),
    include_bytes!("../../../../../assets/pester/40_DC316F1A0A3E2764.png"),
    include_bytes!("../../../../../assets/pester/41_21718CEE7B3DA135.png"),
    include_bytes!("../../../../../assets/pester/42_15BF35EEB3555009.png"),
    include_bytes!("../../../../../assets/pester/43_CEC4215BE84DA143.png"),
    include_bytes!("../../../../../assets/pester/44_D3A405A9FEC711E7.png"),
    include_bytes!("../../../../../assets/pester/45_B2353DC99CB78C43.png"),
    include_bytes!("../../../../../assets/pester/46_B39FFA7896C649F2.png"),
    include_bytes!("../../../../../assets/pester/47_5AB16AA8654ED423.png"),
    include_bytes!("../../../../../assets/pester/48_AC61F6722B2E4959.png"),
    include_bytes!("../../../../../assets/pester/49_400F5BD87E4BFD1F.png"),
    include_bytes!("../../../../../assets/pester/50_5D22FC3D16212FF3.png"),
    include_bytes!("../../../../../assets/pester/51_8CE8ECB83589EF2F.png"),
    include_bytes!("../../../../../assets/pester/52_9E1CA69DBE127EC8.png"),
];

#[cfg(test)]
mod tests {
    use super::PESTER_PROFILE_PNGS;

    #[test]
    fn reviewed_profile_pngs_have_expected_dimensions() {
        assert_eq!(PESTER_PROFILE_PNGS.len(), 50);
        for png in PESTER_PROFILE_PNGS {
            let reader = png::Decoder::new(std::io::Cursor::new(png))
                .read_info()
                .expect("Pester profile PNG decodes");
            assert_eq!((reader.info().width, reader.info().height), (512, 1024));
        }
    }
}
