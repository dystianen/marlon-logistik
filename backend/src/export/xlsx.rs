//! Report workbook. Every figure comes from `domain::reports`, so the file always
//! matches what the screen shows.

use chrono::{Datelike, NaiveDate};
use rust_xlsxwriter::{ExcelDateTime, Format, FormatBorder, Workbook, Worksheet, XlsxError};

use crate::{
    domain::{
        orders::{DoStatus, OrderView, PaymentStatus},
        payments::Receivables,
        reports::{Period, ProfitLoss, Spending, VehicleRow, Yearly},
        settings::BusinessSettings,
        taxes::TaxKind,
    },
    error::{AppError, AppResult},
};

pub enum ReportSheet {
    ProfitLoss(ProfitLoss),
    Vehicles(Vec<VehicleRow>),
    Orders(Vec<OrderView>),
    Receivables(Receivables),
    Spending(Spending),
    /// Two sheets: 12 months + total, and per truck for the year.
    Yearly(Yearly),
}

struct Formats {
    title: Format,
    bold: Format,
    header: Format,
    money: Format,
    date: Format,
    total_label: Format,
    total_money: Format,
}

impl Formats {
    fn new() -> Formats {
        let total = Format::new().set_bold().set_border_top(FormatBorder::Thin);
        Formats {
            title: Format::new().set_bold().set_font_size(14),
            bold: Format::new().set_bold(),
            header: Format::new()
                .set_bold()
                .set_border_bottom(FormatBorder::Thin),
            money: Format::new().set_num_format("#,##0"),
            date: Format::new().set_num_format("dd/mm/yyyy"),
            total_label: total.clone(),
            total_money: total.set_num_format("#,##0"),
        }
    }
}

fn x(e: XlsxError) -> AppError {
    AppError::Internal(e.into())
}

fn fmt_date(d: NaiveDate) -> String {
    d.format("%d/%m/%Y").to_string()
}

fn excel_date(d: NaiveDate) -> AppResult<ExcelDateTime> {
    ExcelDateTime::from_ymd(d.year() as u16, d.month() as u8, d.day() as u8).map_err(x)
}

/// Writes the title block and the header row; returns the first data row.
fn heading(
    ws: &mut Worksheet,
    f: &Formats,
    settings: &BusinessSettings,
    title: &str,
    period: Option<&Period>,
    columns: &[(&str, f64)],
) -> AppResult<u32> {
    ws.write_string_with_format(0, 0, &settings.business_name, &f.title)
        .map_err(x)?;
    ws.write_string_with_format(1, 0, title, &f.bold)
        .map_err(x)?;
    if let Some(p) = period {
        ws.write_string(
            2,
            0,
            format!("Periode: {} – {}", fmt_date(p.from), fmt_date(p.to)),
        )
        .map_err(x)?;
    }
    for (i, (name, width)) in columns.iter().enumerate() {
        ws.write_string_with_format(4, i as u16, *name, &f.header)
            .map_err(x)?;
        ws.set_column_width(i as u16, *width).map_err(x)?;
    }
    Ok(5)
}

fn money(ws: &mut Worksheet, f: &Formats, row: u32, col: u16, v: i64) -> AppResult<()> {
    ws.write_number_with_format(row, col, v as f64, &f.money)
        .map_err(x)?;
    Ok(())
}

fn date(ws: &mut Worksheet, f: &Formats, row: u32, col: u16, d: NaiveDate) -> AppResult<()> {
    ws.write_datetime_with_format(row, col, excel_date(d)?, &f.date)
        .map_err(x)?;
    Ok(())
}

fn text(ws: &mut Worksheet, row: u32, col: u16, s: &str) -> AppResult<()> {
    ws.write_string(row, col, s).map_err(x)?;
    Ok(())
}

/// A bold "Total" row with money totals at the given columns.
fn total_row(ws: &mut Worksheet, f: &Formats, row: u32, cols: &[(u16, i64)]) -> AppResult<()> {
    ws.write_string_with_format(row, 0, "Total", &f.total_label)
        .map_err(x)?;
    for (col, v) in cols {
        ws.write_number_with_format(row, *col, *v as f64, &f.total_money)
            .map_err(x)?;
    }
    Ok(())
}

pub fn status_label(s: DoStatus) -> &'static str {
    match s {
        DoStatus::Dibuat => "Dibuat",
        DoStatus::Berangkat => "Berangkat",
        DoStatus::Diterima => "Diterima",
        DoStatus::Lunas => "Lunas",
        DoStatus::Batal => "Batal",
    }
}

fn payment_label(s: PaymentStatus) -> &'static str {
    match s {
        PaymentStatus::Belum => "Belum bayar",
        PaymentStatus::Sebagian => "Sebagian",
        PaymentStatus::Lunas => "Lunas",
    }
}

pub fn tax_label(kind: &str) -> &'static str {
    match TaxKind::parse(kind) {
        Some(TaxKind::StnkTahunan) => "STNK tahunan",
        Some(TaxKind::Stnk5Tahunan) => "STNK 5 tahunan",
        Some(TaxKind::Kir) => "KIR",
        _ => "Lainnya",
    }
}

fn profit_loss(
    ws: &mut Worksheet,
    f: &Formats,
    s: &BusinessSettings,
    pl: &ProfitLoss,
) -> AppResult<()> {
    ws.set_name("Laba Rugi").map_err(x)?;
    let mut row = heading(
        ws,
        f,
        s,
        "Laporan Laba Rugi",
        Some(&pl.period),
        &[("Keterangan", 34.0), ("Jumlah (Rp)", 18.0)],
    )?;
    let lines: [(&str, i64, bool); 11] = [
        ("Pendapatan DO", pl.revenue, false),
        ("Modal berangkat", pl.do_costs.departure, false),
        ("Jasa muat", pl.do_costs.loading, false),
        ("Jasa bongkar", pl.do_costs.unloading, false),
        ("Total biaya DO", pl.do_costs.total, true),
        ("Laba kotor DO", pl.gross_profit, true),
        ("Maintenance", pl.maintenance, false),
        ("Pajak kendaraan", pl.taxes, false),
        ("Pengeluaran bulanan", pl.expenses, false),
        ("Uang jalan operasional", pl.trips, false),
        ("Laba bersih", pl.net_profit, true),
    ];
    for (label, v, strong) in lines {
        if strong {
            ws.write_string_with_format(row, 0, label, &f.total_label)
                .map_err(x)?;
            ws.write_number_with_format(row, 1, v as f64, &f.total_money)
                .map_err(x)?;
        } else {
            text(ws, row, 0, label)?;
            money(ws, f, row, 1, v)?;
        }
        row += 1;
    }
    row += 1;
    text(ws, row, 0, "Jumlah DO")?;
    ws.write_number(row, 1, pl.order_count as f64).map_err(x)?;
    text(ws, row + 1, 0, "DO dengan laba sementara")?;
    ws.write_number(row + 1, 1, pl.provisional_count as f64)
        .map_err(x)?;
    Ok(())
}

fn vehicles(
    ws: &mut Worksheet,
    f: &Formats,
    s: &BusinessSettings,
    p: &Period,
    rows: &[VehicleRow],
) -> AppResult<()> {
    ws.set_name("Per Truk").map_err(x)?;
    let cols = [
        ("Plat", 22.0),
        ("Jumlah DO", 10.0),
        ("Pendapatan", 16.0),
        ("Biaya DO", 16.0),
        ("Maintenance", 14.0),
        ("Pajak", 14.0),
        ("Pengeluaran", 14.0),
        ("Laba", 16.0),
    ];
    let mut row = heading(ws, f, s, "Laporan per Truk", Some(p), &cols)?;
    let mut totals = [0i64; 6];
    for v in rows {
        if v.category == "operasional" {
            text(ws, row, 0, &format!("{} (operasional)", v.plate))?;
        } else {
            text(ws, row, 0, &v.plate)?;
        }
        ws.write_number(row, 1, v.order_count as f64).map_err(x)?;
        let vals = [
            v.revenue,
            v.do_costs,
            v.maintenance,
            v.taxes,
            v.expenses,
            v.profit,
        ];
        for (i, val) in vals.iter().enumerate() {
            money(ws, f, row, 2 + i as u16, *val)?;
            totals[i] += val;
        }
        row += 1;
    }
    let cols: Vec<(u16, i64)> = totals
        .iter()
        .enumerate()
        .map(|(i, v)| (2 + i as u16, *v))
        .collect();
    total_row(ws, f, row, &cols)
}

fn orders(
    ws: &mut Worksheet,
    f: &Formats,
    s: &BusinessSettings,
    p: &Period,
    list: &[OrderView],
) -> AppResult<()> {
    ws.set_name("Daftar DO").map_err(x)?;
    let cols = [
        ("No. DO", 16.0),
        ("Tanggal", 12.0),
        ("Truk", 12.0),
        ("Customer", 24.0),
        ("Tujuan", 18.0),
        ("Harga", 14.0),
        ("Modal berangkat", 15.0),
        ("Jasa muat", 12.0),
        ("Jasa bongkar", 12.0),
        ("Laba", 14.0),
        ("Status", 11.0),
        ("Pembayaran", 12.0),
        ("Dibayar", 14.0),
    ];
    let mut row = heading(ws, f, s, "Daftar DO", Some(p), &cols)?;
    let mut t = [0i64; 6];
    for o in list {
        let cancelled = o.status == DoStatus::Batal;
        text(ws, row, 0, &o.number)?;
        date(ws, f, row, 1, o.date)?;
        text(ws, row, 2, &o.vehicle.plate)?;
        text(ws, row, 3, &o.customer.name)?;
        text(ws, row, 4, o.destination.as_deref().unwrap_or(""))?;
        let price = if cancelled { 0 } else { o.price };
        let vals = [
            price,
            o.departure_cost,
            o.loading_fee,
            o.unloading_fee,
            o.profit,
        ];
        for (i, v) in vals.iter().enumerate() {
            money(ws, f, row, 5 + i as u16, *v)?;
            t[i] += v;
        }
        let mut status = status_label(o.status).to_string();
        if !o.profit_final && !cancelled {
            status.push_str(" (laba sementara)");
        }
        text(ws, row, 10, &status)?;
        text(ws, row, 11, payment_label(o.payment_status))?;
        money(ws, f, row, 12, o.paid)?;
        t[5] += o.paid;
        row += 1;
    }
    total_row(
        ws,
        f,
        row,
        &[
            (5, t[0]),
            (6, t[1]),
            (7, t[2]),
            (8, t[3]),
            (9, t[4]),
            (12, t[5]),
        ],
    )
}

fn receivables(
    ws: &mut Worksheet,
    f: &Formats,
    s: &BusinessSettings,
    r: &Receivables,
    today: NaiveDate,
) -> AppResult<()> {
    ws.set_name("Piutang").map_err(x)?;
    let cols = [
        ("Customer", 26.0),
        ("No. DO", 16.0),
        ("Tgl diterima", 13.0),
        ("Harga", 14.0),
        ("Dibayar", 14.0),
        ("Sisa", 14.0),
        ("Umur (hari)", 11.0),
    ];
    let mut row = heading(
        ws,
        f,
        s,
        &format!("Piutang per {}", fmt_date(today)),
        None,
        &cols,
    )?;
    for c in &r.customers {
        for o in &c.orders {
            text(ws, row, 0, &c.name)?;
            text(ws, row, 1, &o.number)?;
            date(ws, f, row, 2, o.receipt_date)?;
            money(ws, f, row, 3, o.price)?;
            money(ws, f, row, 4, o.paid)?;
            money(ws, f, row, 5, o.outstanding)?;
            ws.write_number(row, 6, o.age_days as f64).map_err(x)?;
            row += 1;
        }
    }
    total_row(ws, f, row, &[(5, r.total)])
}

fn spending(
    ws: &mut Worksheet,
    f: &Formats,
    s: &BusinessSettings,
    p: &Period,
    sp: &Spending,
) -> AppResult<()> {
    ws.set_name("Pengeluaran").map_err(x)?;
    let cols = [
        ("Jenis", 22.0),
        ("Tanggal", 12.0),
        ("Keterangan", 34.0),
        ("Truk", 12.0),
        ("Jumlah", 14.0),
    ];
    let mut row = heading(ws, f, s, "Laporan Pengeluaran", Some(p), &cols)?;
    for m in &sp.maintenance.items {
        text(ws, row, 0, "Maintenance")?;
        date(ws, f, row, 1, m.date)?;
        text(ws, row, 2, &m.description)?;
        text(ws, row, 3, &m.plate)?;
        money(ws, f, row, 4, m.cost)?;
        row += 1;
    }
    for t in &sp.taxes.items {
        text(ws, row, 0, &format!("Pajak · {}", tax_label(&t.kind)))?;
        date(ws, f, row, 1, t.paid_date)?;
        text(ws, row, 2, &format!("Jatuh tempo {}", fmt_date(t.due_date)))?;
        text(ws, row, 3, &t.plate)?;
        money(ws, f, row, 4, t.cost)?;
        row += 1;
    }
    for g in &sp.expenses.by_category {
        for e in &g.items {
            text(ws, row, 0, &g.name)?;
            date(ws, f, row, 1, e.date)?;
            text(ws, row, 2, e.description.as_deref().unwrap_or(""))?;
            text(ws, row, 3, e.plate.as_deref().unwrap_or(""))?;
            money(ws, f, row, 4, e.amount)?;
            row += 1;
        }
    }
    let total = sp.maintenance.total + sp.taxes.total + sp.expenses.total;
    total_row(ws, f, row, &[(4, total)])
}

fn yearly(wb: &mut Workbook, f: &Formats, s: &BusinessSettings, y: &Yearly) -> AppResult<()> {
    const MONTHS: [&str; 12] = [
        "Januari",
        "Februari",
        "Maret",
        "April",
        "Mei",
        "Juni",
        "Juli",
        "Agustus",
        "September",
        "Oktober",
        "November",
        "Desember",
    ];
    let ws = wb.add_worksheet();
    ws.set_name("Tahunan").map_err(x)?;
    let cols = [
        ("Bulan", 14.0),
        ("Jumlah DO", 10.0),
        ("Pendapatan", 16.0),
        ("Biaya DO", 16.0),
        ("Maintenance", 14.0),
        ("Pajak", 14.0),
        ("Pengeluaran", 14.0),
        ("Laba bersih", 16.0),
    ];
    let mut row = heading(
        ws,
        f,
        s,
        &format!("Laporan Tahunan {}", y.year),
        None,
        &cols,
    )?;
    for (i, m) in y.months.iter().enumerate() {
        text(ws, row, 0, MONTHS[i])?;
        ws.write_number(row, 1, m.order_count as f64).map_err(x)?;
        for (j, v) in [
            m.revenue,
            m.do_costs,
            m.maintenance,
            m.taxes,
            m.expenses,
            m.net_profit,
        ]
        .iter()
        .enumerate()
        {
            money(ws, f, row, 2 + j as u16, *v)?;
        }
        row += 1;
    }
    let t = &y.totals;
    total_row(
        ws,
        f,
        row,
        &[
            (2, t.revenue),
            (3, t.do_costs),
            (4, t.maintenance),
            (5, t.taxes),
            (6, t.expenses),
            (7, t.net_profit),
        ],
    )?;
    let period = Period {
        from: NaiveDate::from_ymd_opt(y.year, 1, 1).unwrap_or_default(),
        to: NaiveDate::from_ymd_opt(y.year, 12, 31).unwrap_or_default(),
    };
    let ws = wb.add_worksheet();
    vehicles(ws, f, s, &period, &y.per_vehicle)?;
    ws.set_name("Per Truk Tahunan").map_err(x)?;
    Ok(())
}

pub fn workbook(
    reports: &[ReportSheet],
    settings: &BusinessSettings,
    period: &Period,
    today: NaiveDate,
) -> AppResult<Vec<u8>> {
    let f = Formats::new();
    let mut wb = Workbook::new();
    for r in reports {
        if let ReportSheet::Yearly(y) = r {
            yearly(&mut wb, &f, settings, y)?;
            continue;
        }
        let ws = wb.add_worksheet();
        match r {
            ReportSheet::Yearly(_) => unreachable!("handled above"),
            ReportSheet::ProfitLoss(pl) => profit_loss(ws, &f, settings, pl)?,
            ReportSheet::Vehicles(v) => vehicles(ws, &f, settings, period, v)?,
            ReportSheet::Orders(o) => orders(ws, &f, settings, period, o)?,
            ReportSheet::Receivables(r) => receivables(ws, &f, settings, r, today)?,
            ReportSheet::Spending(s) => spending(ws, &f, settings, period, s)?,
        }
    }
    wb.save_to_buffer().map_err(x)
}
