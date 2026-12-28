// 把 assets/app.ico 与 app.manifest 装配为资源目录（.rsrc$01）与资源数据（.rsrc$02）。
use std::fs;
use std::path::Path;

const ICON_TYPE: u32 = 3;
const GROUP_ICON_TYPE: u32 = 14;
const VERSION_TYPE: u32 = 16;
const MANIFEST_TYPE: u32 = 24;

pub fn generate(ico: &Path, manifest: &[u8], version: &str) -> Vec<u8> {
    println!("cargo:rerun-if-changed={}", ico.display());
    let bytes = fs::read(ico).unwrap_or_else(|e| panic!("读取图标 {} 失败: {e}", ico.display()));
    assert!(bytes.len() >= 6, "ICO 文件过短");
    let count = u16::from_le_bytes([bytes[4], bytes[5]]) as usize;
    let mut resources: Vec<(u32, u32, Vec<u8>)> = Vec::new();
    let mut group = Vec::with_capacity(6 + 14 * count);
    group.extend_from_slice(&0u16.to_le_bytes());
    group.extend_from_slice(&1u16.to_le_bytes());
    group.extend_from_slice(&(count as u16).to_le_bytes());

    for i in 0..count {
        let o = 6 + i * 16;
        assert!(o + 16 <= bytes.len(), "ICO 目录项越界");
        let len = u32::from_le_bytes(bytes[o + 8..o + 12].try_into().unwrap()) as usize;
        let off = u32::from_le_bytes(bytes[o + 12..o + 16].try_into().unwrap()) as usize;
        assert!(
            off.checked_add(len).is_some_and(|end| end <= bytes.len()),
            "ICO 图像数据越界"
        );
        let data = &bytes[off..off + len];
        group.extend_from_slice(&bytes[o..o + 4]); // 宽/高/色数/保留
        group.extend_from_slice(&bytes[o + 4..o + 8]); // planes / bitcount
        group.extend_from_slice(&(len as u32).to_le_bytes());
        group.extend_from_slice(&((i + 1) as u16).to_le_bytes());
        resources.push((ICON_TYPE, (i + 1) as u32, data.to_vec()));
    }
    resources.push((GROUP_ICON_TYPE, 1, group));
    resources.push((VERSION_TYPE, 1, crate::version_info::build(version)));
    resources.push((MANIFEST_TYPE, 1, manifest.to_vec()));

    // 资源数据段：每项 4 字节对齐
    let mut rsrc2 = Vec::new();
    let mut datas = Vec::with_capacity(resources.len());
    for (_, _, data) in &resources {
        datas.push((rsrc2.len() as u32, data.len() as u32));
        rsrc2.extend_from_slice(data);
        while rsrc2.len() % 4 != 0 {
            rsrc2.push(0);
        }
    }

    // 资源目录树：根（按类型）→ 类型目录（按 ID）→ 语言目录（单条 0x0409）→ 数据入口表
    let mut types: Vec<(u32, Vec<usize>)> = Vec::new();
    for (i, (ty, _, _)) in resources.iter().enumerate() {
        match types.iter_mut().find(|(t, _)| t == ty) {
            Some((_, ids)) => ids.push(i),
            None => types.push((*ty, vec![i])),
        }
    }
    types.sort_by_key(|(t, _)| *t);
    for (_, ids) in &mut types {
        ids.sort_by_key(|&i| resources[i].1);
    }
    let root_len = 16 + 8 * types.len();
    let mut offsets = Vec::with_capacity(types.len());
    let mut next = root_len;
    for (_, ids) in &types {
        let type_off = next;
        next += 16 + 8 * ids.len();
        let mut lang_offs = Vec::with_capacity(ids.len());
        for _ in ids {
            lang_offs.push(next);
            next += 16 + 8;
        }
        offsets.push((type_off, lang_offs));
    }
    let data_start = next;
    let mut rsrc1 = vec![0u8; data_start + 16 * resources.len()];
    put_u16(&mut rsrc1, 14, types.len() as u16);
    for (slot, ((ty, ids), (type_off, lang_offs))) in types.iter().zip(&offsets).enumerate() {
        put_u32(&mut rsrc1, 16 + slot * 8, *ty);
        put_u32(&mut rsrc1, 20 + slot * 8, 0x8000_0000 | *type_off as u32);
        put_u16(&mut rsrc1, *type_off + 14, ids.len() as u16);
        for (n, &idx) in ids.iter().enumerate() {
            let e = *type_off + 16 + n * 8;
            put_u32(&mut rsrc1, e, resources[idx].1);
            put_u32(&mut rsrc1, e + 4, 0x8000_0000 | lang_offs[n] as u32);
            // 语言目录：单条 0x0409，最高位 0 指向数据入口
            let lang_off = lang_offs[n];
            put_u16(&mut rsrc1, lang_off + 14, 1);
            put_u32(&mut rsrc1, lang_off + 16, 0x0409);
            put_u32(&mut rsrc1, lang_off + 20, (data_start + idx * 16) as u32);
        }
    }
    let mut reloc_offs = Vec::with_capacity(resources.len());
    for (idx, (off, len)) in datas.iter().enumerate() {
        let e = data_start + idx * 16;
        put_u32(&mut rsrc1, e, *off);
        put_u32(&mut rsrc1, e + 4, *len);
        reloc_offs.push(e as u32);
    }
    crate::coff::build(&rsrc1, &rsrc2, &reloc_offs)
}

fn put_u16(buf: &mut [u8], off: usize, v: u16) {
    buf[off..off + 2].copy_from_slice(&v.to_le_bytes());
}

fn put_u32(buf: &mut [u8], off: usize, v: u32) {
    buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
}
