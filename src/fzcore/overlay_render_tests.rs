use super::*;

fn zone(id: usize, l: i32, t: i32, r: i32, b: i32) -> PixelZone {
    PixelZone {
        id,
        rect: RECT {
            left: l,
            top: t,
            right: r,
            bottom: b,
        },
    }
}

#[test]
fn client_rects_subtract_positive_work_origin() {
    // 副屏在主屏右侧：work 原点 (1920, 48)
    let work = RECT {
        left: 1920,
        top: 48,
        right: 3520,
        bottom: 948,
    };
    let zones = vec![zone(0, 1920, 48, 2453, 948), zone(1, 2453, 48, 2986, 948)];
    let converted = client_rects(work, &zones);
    assert_eq!(
        converted,
        vec![
            RECT {
                left: 0,
                top: 0,
                right: 533,
                bottom: 900
            },
            RECT {
                left: 533,
                top: 0,
                right: 1066,
                bottom: 900
            }
        ]
    );
}

#[test]
fn client_rects_subtract_negative_work_origin() {
    // 副屏在主屏上方：work 原点 (0, -2160)
    let work = RECT {
        left: 0,
        top: -2160,
        right: 3840,
        bottom: -48,
    };
    let zones = vec![zone(2, 300, -1480, 2070, -752)];
    let converted = client_rects(work, &zones);
    assert_eq!(
        converted,
        vec![RECT {
            left: 300,
            top: 680,
            right: 2070,
            bottom: 1408
        }]
    );
}

#[test]
fn client_rects_keep_zero_origin() {
    let work = RECT {
        left: 0,
        top: 0,
        right: 1600,
        bottom: 900,
    };
    let zones = vec![zone(0, 10, 20, 30, 40)];
    assert_eq!(
        client_rects(work, &zones),
        vec![RECT {
            left: 10,
            top: 20,
            right: 30,
            bottom: 40
        }]
    );
}

#[test]
fn rgb_maps_hex_channels_to_colorref() {
    // #RRGGBB 的 R 在最低字节，与 COLORREF 0x00BBGGRR 同序
    assert_eq!(rgb((0x12, 0x34, 0x56)).0, 0x0056_3412);
}
