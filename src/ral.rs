// Bảng màu RAL Classic (giá trị RGB gần đúng để hiển thị trên màn hình)
use crate::model::Rgb;

const fn h(x: u32) -> Rgb {
    [(x >> 16) as u8, (x >> 8) as u8, x as u8]
}

pub const RAL: &[(&str, Rgb, &str)] = &[
    ("RAL 1000", h(0xBEBD7F), "Green beige"), ("RAL 1001", h(0xC2B078), "Beige"), ("RAL 1002", h(0xC6A664), "Sand yellow"),
    ("RAL 1003", h(0xE5BE01), "Signal yellow"), ("RAL 1004", h(0xCDA434), "Golden yellow"), ("RAL 1005", h(0xA98307), "Honey yellow"),
    ("RAL 1006", h(0xE4A010), "Maize yellow"), ("RAL 1007", h(0xDC9D00), "Daffodil yellow"), ("RAL 1011", h(0x8A6642), "Brown beige"),
    ("RAL 1012", h(0xC7B446), "Lemon yellow"), ("RAL 1013", h(0xEAE6CA), "Oyster white"), ("RAL 1014", h(0xE1CC4F), "Ivory"),
    ("RAL 1015", h(0xE6D690), "Light ivory"), ("RAL 1016", h(0xEDFF21), "Sulfur yellow"), ("RAL 1017", h(0xF5D033), "Saffron yellow"),
    ("RAL 1018", h(0xF8F32B), "Zinc yellow"), ("RAL 1019", h(0x9E9764), "Grey beige"), ("RAL 1020", h(0x999950), "Olive yellow"),
    ("RAL 1021", h(0xF3DA0B), "Rape yellow"), ("RAL 1023", h(0xFAD201), "Traffic yellow"), ("RAL 1024", h(0xAEA04B), "Ochre yellow"),
    ("RAL 1026", h(0xFFFF00), "Luminous yellow"), ("RAL 1027", h(0x9D9101), "Curry"), ("RAL 1028", h(0xF4A900), "Melon yellow"),
    ("RAL 1032", h(0xD6AE01), "Broom yellow"), ("RAL 1033", h(0xF3A505), "Dahlia yellow"), ("RAL 1034", h(0xEFA94A), "Pastel yellow"),
    ("RAL 1035", h(0x6A5D4D), "Pearl beige"), ("RAL 1036", h(0x705335), "Pearl gold"), ("RAL 1037", h(0xF39F18), "Sun yellow"),
    ("RAL 2000", h(0xED760E), "Yellow orange"), ("RAL 2001", h(0xC93C20), "Red orange"), ("RAL 2002", h(0xCB2821), "Vermilion"),
    ("RAL 2003", h(0xFF7514), "Pastel orange"), ("RAL 2004", h(0xF44611), "Pure orange"), ("RAL 2005", h(0xFF2301), "Luminous orange"),
    ("RAL 2007", h(0xFFA420), "Luminous bright orange"), ("RAL 2008", h(0xF75E25), "Bright red orange"), ("RAL 2009", h(0xF54021), "Traffic orange"),
    ("RAL 2010", h(0xD84B20), "Signal orange"), ("RAL 2011", h(0xEC7C26), "Deep orange"), ("RAL 2012", h(0xE55137), "Salmon orange"),
    ("RAL 2013", h(0xC35831), "Pearl orange"),
    ("RAL 3000", h(0xAF2B1E), "Flame red"), ("RAL 3001", h(0xA52019), "Signal red"), ("RAL 3002", h(0xA2231D), "Carmine red"),
    ("RAL 3003", h(0x9B111E), "Ruby red"), ("RAL 3004", h(0x75151E), "Purple red"), ("RAL 3005", h(0x5E2129), "Wine red"),
    ("RAL 3007", h(0x412227), "Black red"), ("RAL 3009", h(0x642424), "Oxide red"), ("RAL 3011", h(0x781F19), "Brown red"),
    ("RAL 3012", h(0xC1876B), "Beige red"), ("RAL 3013", h(0xA12312), "Tomato red"), ("RAL 3014", h(0xD36E70), "Antique pink"),
    ("RAL 3015", h(0xEA899A), "Light pink"), ("RAL 3016", h(0xB32821), "Coral red"), ("RAL 3017", h(0xE63244), "Rose"),
    ("RAL 3018", h(0xD53032), "Strawberry red"), ("RAL 3020", h(0xCC0605), "Traffic red"), ("RAL 3022", h(0xD95030), "Salmon pink"),
    ("RAL 3024", h(0xF80000), "Luminous red"), ("RAL 3026", h(0xFE0000), "Luminous bright red"), ("RAL 3027", h(0xC51D34), "Raspberry red"),
    ("RAL 3028", h(0xCB3234), "Pure red"), ("RAL 3031", h(0xB32428), "Orient red"), ("RAL 3032", h(0x721422), "Pearl ruby red"),
    ("RAL 3033", h(0xB44C43), "Pearl pink"),
    ("RAL 4001", h(0x6D3F5B), "Red lilac"), ("RAL 4002", h(0x922B3E), "Red violet"), ("RAL 4003", h(0xDE4C8A), "Heather violet"),
    ("RAL 4004", h(0x641C34), "Claret violet"), ("RAL 4005", h(0x6C4675), "Blue lilac"), ("RAL 4006", h(0xA03472), "Traffic purple"),
    ("RAL 4007", h(0x4A192C), "Purple violet"), ("RAL 4008", h(0x924E7D), "Signal violet"), ("RAL 4009", h(0xA18594), "Pastel violet"),
    ("RAL 4010", h(0xCF3476), "Telemagenta"), ("RAL 4011", h(0x8673A1), "Pearl violet"), ("RAL 4012", h(0x6C6874), "Pearl blackberry"),
    ("RAL 5000", h(0x354D73), "Violet blue"), ("RAL 5001", h(0x1F3438), "Green blue"), ("RAL 5002", h(0x20214F), "Ultramarine blue"),
    ("RAL 5003", h(0x1D1E33), "Sapphire blue"), ("RAL 5004", h(0x18171C), "Black blue"), ("RAL 5005", h(0x1E2460), "Signal blue"),
    ("RAL 5007", h(0x3E5F8A), "Brillant blue"), ("RAL 5008", h(0x26252D), "Grey blue"), ("RAL 5009", h(0x025669), "Azure blue"),
    ("RAL 5010", h(0x0E294B), "Gentian blue"), ("RAL 5011", h(0x231A24), "Steel blue"), ("RAL 5012", h(0x3B83BD), "Light blue"),
    ("RAL 5013", h(0x1E213D), "Cobalt blue"), ("RAL 5014", h(0x606E8C), "Pigeon blue"), ("RAL 5015", h(0x2271B3), "Sky blue"),
    ("RAL 5017", h(0x063971), "Traffic blue"), ("RAL 5018", h(0x3F888F), "Turquoise blue"), ("RAL 5019", h(0x1B5583), "Capri blue"),
    ("RAL 5020", h(0x1D334A), "Ocean blue"), ("RAL 5021", h(0x256D7B), "Water blue"), ("RAL 5022", h(0x252850), "Night blue"),
    ("RAL 5023", h(0x49678D), "Distant blue"), ("RAL 5024", h(0x5D9B9B), "Pastel blue"), ("RAL 5025", h(0x2A6478), "Pearl gentian blue"),
    ("RAL 5026", h(0x102C54), "Pearl night blue"),
    ("RAL 6000", h(0x316650), "Patina green"), ("RAL 6001", h(0x287233), "Emerald green"), ("RAL 6002", h(0x2D572C), "Leaf green"),
    ("RAL 6003", h(0x424632), "Olive green"), ("RAL 6004", h(0x1F3A3D), "Blue green"), ("RAL 6005", h(0x2F4538), "Moss green"),
    ("RAL 6006", h(0x3E3B32), "Grey olive"), ("RAL 6007", h(0x343B29), "Bottle green"), ("RAL 6008", h(0x39352A), "Brown green"),
    ("RAL 6009", h(0x31372B), "Fir green"), ("RAL 6010", h(0x35682D), "Grass green"), ("RAL 6011", h(0x587246), "Reseda green"),
    ("RAL 6012", h(0x343E40), "Black green"), ("RAL 6013", h(0x6C7156), "Reed green"), ("RAL 6014", h(0x47402E), "Yellow olive"),
    ("RAL 6015", h(0x3B3C36), "Black olive"), ("RAL 6016", h(0x1E5945), "Turquoise green"), ("RAL 6017", h(0x4C9141), "May green"),
    ("RAL 6018", h(0x57A639), "Yellow green"), ("RAL 6019", h(0xBDECB6), "Pastel green"), ("RAL 6020", h(0x2E3A23), "Chrome green"),
    ("RAL 6021", h(0x89AC76), "Pale green"), ("RAL 6022", h(0x25221B), "Olive drab"), ("RAL 6024", h(0x308446), "Traffic green"),
    ("RAL 6025", h(0x3D642D), "Fern green"), ("RAL 6026", h(0x015D52), "Opal green"), ("RAL 6027", h(0x84C3BE), "Light green"),
    ("RAL 6028", h(0x2C5545), "Pine green"), ("RAL 6029", h(0x20603D), "Mint green"), ("RAL 6032", h(0x317F43), "Signal green"),
    ("RAL 6033", h(0x497E76), "Mint turquoise"), ("RAL 6034", h(0x7FB5B5), "Pastel turquoise"), ("RAL 6035", h(0x1C542D), "Pearl green"),
    ("RAL 6036", h(0x193737), "Pearl opal green"), ("RAL 6037", h(0x008F39), "Pure green"), ("RAL 6038", h(0x00BB2D), "Luminous green"),
    ("RAL 7000", h(0x78858B), "Squirrel grey"), ("RAL 7001", h(0x8A9597), "Silver grey"), ("RAL 7002", h(0x7E7B52), "Olive grey"),
    ("RAL 7003", h(0x6C7059), "Moss grey"), ("RAL 7004", h(0x969992), "Signal grey"), ("RAL 7005", h(0x646B63), "Mouse grey"),
    ("RAL 7006", h(0x6D6552), "Beige grey"), ("RAL 7008", h(0x6A5F31), "Khaki grey"), ("RAL 7009", h(0x4D5645), "Green grey"),
    ("RAL 7010", h(0x4C514A), "Tarpaulin grey"), ("RAL 7011", h(0x434B4D), "Iron grey"), ("RAL 7012", h(0x4E5754), "Basalt grey"),
    ("RAL 7013", h(0x464531), "Brown grey"), ("RAL 7015", h(0x434750), "Slate grey"), ("RAL 7016", h(0x293133), "Anthracite grey"),
    ("RAL 7021", h(0x23282B), "Black grey"), ("RAL 7022", h(0x332F2C), "Umbra grey"), ("RAL 7023", h(0x686C5E), "Concrete grey"),
    ("RAL 7024", h(0x474A51), "Graphite grey"), ("RAL 7026", h(0x2F353B), "Granite grey"), ("RAL 7030", h(0x8B8C7A), "Stone grey"),
    ("RAL 7031", h(0x474B4E), "Blue grey"), ("RAL 7032", h(0xB8B799), "Pebble grey"), ("RAL 7033", h(0x7D8471), "Cement grey"),
    ("RAL 7034", h(0x8F8B66), "Yellow grey"), ("RAL 7035", h(0xD7D7D7), "Light grey"), ("RAL 7036", h(0x7F7679), "Platinum grey"),
    ("RAL 7037", h(0x7D7F7D), "Dusty grey"), ("RAL 7038", h(0xB5B8B1), "Agate grey"), ("RAL 7039", h(0x6C6960), "Quartz grey"),
    ("RAL 7040", h(0x9DA1AA), "Window grey"), ("RAL 7042", h(0x8D948D), "Traffic grey A"), ("RAL 7043", h(0x4E5452), "Traffic grey B"),
    ("RAL 7044", h(0xCAC4B0), "Silk grey"), ("RAL 7045", h(0x909090), "Telegrey 1"), ("RAL 7046", h(0x82898F), "Telegrey 2"),
    ("RAL 7047", h(0xD0D0D0), "Telegrey 4"), ("RAL 7048", h(0x898176), "Pearl mouse grey"),
    ("RAL 8000", h(0x826C34), "Green brown"), ("RAL 8001", h(0x955F20), "Ochre brown"), ("RAL 8002", h(0x6C3B2A), "Signal brown"),
    ("RAL 8003", h(0x734222), "Clay brown"), ("RAL 8004", h(0x8E402A), "Copper brown"), ("RAL 8007", h(0x59351F), "Fawn brown"),
    ("RAL 8008", h(0x6F4F28), "Olive brown"), ("RAL 8011", h(0x5B3A29), "Nut brown"), ("RAL 8012", h(0x592321), "Red brown"),
    ("RAL 8014", h(0x382C1E), "Sepia brown"), ("RAL 8015", h(0x633A34), "Chestnut brown"), ("RAL 8016", h(0x4C2F27), "Mahogany brown"),
    ("RAL 8017", h(0x45322E), "Chocolate brown"), ("RAL 8019", h(0x403A3A), "Grey brown"), ("RAL 8022", h(0x212121), "Black brown"),
    ("RAL 8023", h(0xA65E2E), "Orange brown"), ("RAL 8024", h(0x79553D), "Beige brown"), ("RAL 8025", h(0x755C48), "Pale brown"),
    ("RAL 8028", h(0x4E3B31), "Terra brown"), ("RAL 8029", h(0x763C28), "Pearl copper"),
    ("RAL 9001", h(0xFDF4E3), "Cream"), ("RAL 9002", h(0xE7EBDA), "Grey white"), ("RAL 9003", h(0xF4F4F4), "Signal white"),
    ("RAL 9004", h(0x282828), "Signal black"), ("RAL 9005", h(0x0A0A0A), "Jet black"), ("RAL 9006", h(0xA5A5A5), "White aluminium"),
    ("RAL 9007", h(0x8F8F8F), "Grey aluminium"), ("RAL 9010", h(0xFFFFFF), "Pure white"), ("RAL 9011", h(0x1C1C1C), "Graphite black"),
    ("RAL 9016", h(0xF6F6F6), "Traffic white"), ("RAL 9017", h(0x1E1E1E), "Traffic black"), ("RAL 9018", h(0xD7D7D7), "Papyrus white"),
    ("RAL 9022", h(0x9C9C9C), "Pearl light grey"), ("RAL 9023", h(0x828282), "Pearl dark grey"),
];

/// Tìm theo mã hoặc tên: "7024", "ral7024", "ral 70", "graphite"…
pub fn search(q: &str) -> Vec<&'static (&'static str, Rgb, &'static str)> {
    let q = q.to_lowercase().replace("ral", "").replace(' ', "");
    if q.is_empty() {
        return RAL.iter().collect();
    }
    let digits = q.chars().all(|c| c.is_ascii_digit());
    let mut v: Vec<_> = RAL
        .iter()
        .filter(|(code, _, name)| {
            let num = &code[4..];
            if digits { num.starts_with(&q) } else { name.to_lowercase().replace(' ', "").contains(&q) }
        })
        .collect();
    if digits {
        v.sort_by_key(|(code, _, _)| &code[4..] != q.as_str());
    }
    v
}

#[cfg(test)]
mod tests {
    #[test]
    fn tim_ral() {
        assert_eq!(super::search("7024")[0].0, "RAL 7024");
        assert_eq!(super::search("ral 9005")[0].0, "RAL 9005");
        assert_eq!(super::search("RAL7035")[0].0, "RAL 7035");
        assert!(super::search("70").iter().all(|e| e.0.starts_with("RAL 70")));
        assert_eq!(super::search("graphite")[0].0, "RAL 7024");
        assert!(super::search("1234").is_empty());
    }
}
