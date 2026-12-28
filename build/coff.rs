// 生成 COFF 目标文件：.rsrc$01 资源目录 + .rsrc$02 数据 + ADDR32NB 重定位。
// 结构对照 MSVC cvtres 对 .res 的输出，使 link.exe 可像合并 rc 资源一样合并进 PE 的 .rsrc 段。

pub fn build(rsrc1: &[u8], rsrc2: &[u8], reloc_offs: &[u32]) -> Vec<u8> {
    let (machine, reloc_type): (u16, u16) = match std::env::var("CARGO_CFG_TARGET_ARCH").as_deref()
    {
        Ok("aarch64") => (0xAA64, 0x0002),
        Ok("x86") => (0x014C, 0x0007),
        _ => (0x8664, 0x0003),
    };
    let header_size = 20 + 2 * 40;
    let raw1 = header_size;
    let raw2 = (raw1 + rsrc1.len() + 3) & !3;
    let reloc_ptr = (raw2 + rsrc2.len() + 3) & !3;
    let sym_ptr = reloc_ptr + reloc_offs.len() * 10;
    let symbol_count = 4u32; // 两个段符号 + 各自 1 条辅助段定义

    let mut out = Vec::new();
    out.extend_from_slice(&machine.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(sym_ptr as u32).to_le_bytes());
    out.extend_from_slice(&symbol_count.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());

    for (name, len, ptr, rel_ptr, rel_cnt) in [
        (
            b".rsrc$01",
            rsrc1.len(),
            raw1,
            reloc_ptr,
            reloc_offs.len() as u16,
        ),
        (b".rsrc$02", rsrc2.len(), raw2, 0, 0),
    ] {
        out.extend_from_slice(name);
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&(len as u32).to_le_bytes());
        out.extend_from_slice(&(ptr as u32).to_le_bytes());
        out.extend_from_slice(&(rel_ptr as u32).to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&rel_cnt.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        // 与 cvtres 产物一致的 INITIALIZED_DATA | MEM_READ | MEM_WRITE；
        // 若只标 MEM_READ，link.exe 合并出的 .rsrc 会让加载器报「不是有效的 Win32 应用程序」
        out.extend_from_slice(&0xC000_0040u32.to_le_bytes());
    }
    assert_eq!(out.len(), header_size);

    out.extend_from_slice(rsrc1);
    while out.len() < raw2 {
        out.push(0);
    }
    out.extend_from_slice(rsrc2);
    while out.len() < reloc_ptr {
        out.push(0);
    }
    // 数据入口的 OffsetToData 字段由链接器重定位到 .rsrc$02 的真实 RVA
    for off in reloc_offs {
        out.extend_from_slice(&off.to_le_bytes());
        out.extend_from_slice(&2u32.to_le_bytes()); // 符号索引：.rsrc$02
        out.extend_from_slice(&reloc_type.to_le_bytes());
    }
    assert_eq!(out.len(), sym_ptr);

    for (name, section_no, len, rel_cnt) in [
        (
            b".rsrc$01",
            1i16,
            rsrc1.len() as u32,
            reloc_offs.len() as u16,
        ),
        (b".rsrc$02", 2i16, rsrc2.len() as u32, 0u16),
    ] {
        out.extend_from_slice(name);
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&section_no.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.push(3); // IMAGE_SYM_CLASS_STATIC
        out.push(1); // 辅助段定义条目数
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&rel_cnt.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&[0u8; 4]); // Selection + 保留
    }
    out.extend_from_slice(&4u32.to_le_bytes()); // 空字符串表
    out
}
