use super::*;
use serde_json::json;

pub(super) fn editable(el: &mut UniversalElement) -> Result<&mut UniversalElement, String> {
    if el.locked {
        return Err("Elemento bloccato".into());
    }
    Ok(el)
}

pub(super) fn annotate(el: &mut UniversalElement, key: &str, value: Value) -> Result<(), String> {
    editable(el)?;
    if el.metadata.is_null() {
        el.metadata = json!({});
    }
    let map = el
        .metadata
        .as_object_mut()
        .ok_or("Metadati incompatibili")?;
    if value.is_null() {
        map.remove(key);
    } else {
        map.insert(key.into(), value);
    }
    Ok(())
}

pub(super) fn component(el: &mut UniversalElement, preset: &str) -> Result<(), String> {
    let (fg, bg, border, width, radius) = match preset {
        "heading" => ("#FFFFFF", "#164265", "#164265", 0., 2.),
        "card" => ("#142E43", "#F1F8FF", "#366489", 0.6, 3.),
        "step" => ("#123D36", "#E1F7EE", "#197360", 0.6, 2.),
        "pair" => ("#3E275E", "#F5EFFF", "#78539C", 0.8, 2.),
        "token" => ("#512F06", "#FFF2CA", "#966017", 0.8, 8.),
        "contrast" => ("#FFFFFF", "#000000", "#FFFFFF", 1., 0.),
        "print" => ("#000000", "#FFFFFF", "#000000", 0.3, 0.),
        _ => return Err("Componente sconosciuto".into()),
    };
    annotate(el, "component", json!({"id":preset,"revision":1}))?;
    let s = &mut el.style;
    s.color = fg.into();
    s.background = bg.into();
    s.border_color = border.into();
    s.border_width = width;
    s.border_radius = radius;
    s.border_style = "solid".into();
    Ok(())
}

pub(super) fn locked(c: &GridCell) -> bool {
    c.metadata.get("locked").and_then(Value::as_bool) == Some(true)
}

pub(super) fn cell(
    el: &mut UniversalElement,
    id: &str,
    text: &Option<String>,
    spoken: &Option<String>,
) -> Result<(), String> {
    let grid = editable(el)?.grid.as_mut().ok_or("Griglia assente")?;
    let mut found = grid.cells.iter_mut().filter(|c| c.id == id);
    let c = found.next().ok_or("Cella assente")?;
    if id.trim().is_empty() || found.next().is_some() || locked(c) {
        return Err("Cella ambigua o protetta".into());
    }
    if text.is_none() && spoken.is_none() {
        return Err("Specificare text o spoken_text".into());
    }
    if let Some(t) = text {
        c.text = t.clone();
    }
    if let Some(t) = spoken {
        c.spoken_text = t.clone();
    }
    Ok(())
}

pub(super) fn removable(c: &GridCell) -> bool {
    c.text.is_empty()
        && c.spoken_text.is_empty()
        && c.concept_id.is_none()
        && c.symbol_id.is_none()
        && c.lemma.is_none()
        && c.svg.is_none()
        && c.image_asset.is_none()
        && c.action.is_none()
        && !c.hidden
        && (c.metadata.is_null() || c.metadata == json!({}))
}

pub(super) fn resize(grid: &mut GridData, id: &str, cols: u32, rows: u32) -> Result<(), String> {
    use std::collections::HashSet;
    if !(1..=20).contains(&cols) || !(1..=40).contains(&rows) {
        return Err("Dimensioni fuori intervallo".into());
    }
    let mut used = HashSet::new();
    let mut occupied = HashSet::new();
    let mut cells = Vec::new();
    let mut source = grid.clone();
    normalize_grid_positions(&mut source);
    for c in &source.cells {
        if !used.insert(c.id.clone()) || c.id.trim().is_empty() {
            return Err("Identificativo cella ambiguo".into());
        }
        let bottom = c.row.saturating_add(c.row_span.max(1));
        let right = c.column.saturating_add(c.column_span.max(1));
        if bottom > rows || right > cols {
            if !removable(c) || c.row_span > 1 || c.column_span > 1 {
                return Err(format!(
                    "Riduzione annullata. Conservare la cella {} ({}, {})",
                    c.id,
                    c.row.saturating_add(1),
                    c.column.saturating_add(1)
                ));
            }
            continue;
        }
        for y in c.row..bottom {
            for x in c.column..right {
                if !occupied.insert((y, x)) {
                    return Err("Celle sovrapposte".into());
                }
            }
        }
        cells.push(c.clone());
    }
    let mut n = 1;
    for row in 0..rows {
        for column in 0..cols {
            if occupied.contains(&(row, column)) {
                continue;
            }
            let key = loop {
                let k = format!("{id}-c{n}");
                n += 1;
                if used.insert(k.clone()) {
                    break k;
                }
            };
            cells.push(GridCell {
                id: key,
                row,
                column,
                row_span: 1,
                column_span: 1,
                ..Default::default()
            });
        }
    }
    cells.sort_by_key(|c| (c.row, c.column));
    grid.cells = cells;
    grid.columns = cols;
    grid.rows = rows;
    if !grid.column_widths.is_empty() {
        grid.column_widths.resize(cols as usize, 1.);
    }
    if !grid.row_heights.is_empty() {
        grid.row_heights.resize(rows as usize, 1.);
    }
    Ok(())
}

// Un componente è un normale elemento editabile, senza riferimenti a stampi esterni.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Insert {
    pub page: String,
    pub id: String,
    pub preset: String,
    pub text: String,
    pub second: Option<String>,
    pub symbol_from: Option<String>,
    pub x_mm: f32,
    pub y_mm: f32,
}

fn bounds(el: &RenderedElement) -> [f32; 4] {
    let (s, c) = el.rotation.to_radians().sin_cos();
    let dx = (c.abs() * el.w_mm + s.abs() * el.h_mm) * 0.5;
    let dy = (s.abs() * el.w_mm + c.abs() * el.h_mm) * 0.5;
    let x = el.x_mm + el.w_mm / 2.;
    let y = el.y_mm + el.h_mm / 2.;
    [x - dx, y - dy, x + dx, y + dy]
}
fn overlaps(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}

pub(super) fn insert(doc: &mut UniversalDocument, p: &Insert) -> Result<(), String> {
    let (kind, w, h) = match p.preset.as_str() {
        "heading" => ("title", 120., 18.),
        "card" => ("button", 48., 48.),
        "step" => ("button", 80., 22.),
        "pair" => ("grid", 100., 42.),
        "token" => ("button", 28., 28.),
        _ => return Err("Modello di inserimento sconosciuto".into()),
    };
    if p.id.trim().is_empty() || p.text.trim().is_empty() {
        return Err("Specificare ID e testo".into());
    }
    if p.second.is_some() && p.preset != "pair" {
        return Err("La seconda parola richiede una coppia".into());
    }
    if doc
        .metadata
        .get("text_pages")
        .and_then(|v| v.get(&p.page))
        .is_some()
    {
        return Err("Usa una pagina di disegno per i componenti a posizione fissa".into());
    }
    let page = doc.page(&p.page).ok_or("Pagina assente")?;
    if page.elements.iter().any(|e| e.id == p.id) {
        return Err("ID già utilizzato".into());
    }
    let margin = doc.page.margin_mm.max(8.);
    let (width, height) = doc.page.dimensions()?;
    let (x, y) = (p.x_mm, p.y_mm);
    if !x.is_finite()
        || !y.is_finite()
        || x < margin
        || y < margin
        || x + w > width - margin
        || y + h > height - margin
    {
        return Err(format!(
            "Componente {w} × {h} mm fuori dai margini di {margin} mm"
        ));
    }
    let rendered = doc.render()?;
    let rp = rendered
        .pages
        .iter()
        .find(|r| r.id == p.page)
        .ok_or("Pagina non renderizzata")?;
    if let Some(other) = rp
        .elements
        .iter()
        .find(|e| e.visible && overlaps([x, y, x + w, y + h], bounds(e)))
    {
        return Err(format!(
            "Spazio occupato da {}. Cambia posizione o aggiungi una pagina.",
            other.id
        ));
    }
    let mut el = new_element(&p.id, kind, p.text.trim());
    el.absolute = true;
    el.disposition = "free".into();
    el.x_mm = x;
    el.y_mm = y;
    el.w_mm = w;
    el.h_mm = h;
    component(&mut el, &p.preset)?;
    el.style.font_size = 4.5;
    el.style.align = "center".into();
    el.style.valign = "middle".into();
    if let Some(source) = &p.symbol_from {
        if p.preset != "card" {
            return Err("Il simbolo richiede una carta".into());
        }
        let src = doc
            .element(&p.page, source)
            .ok_or("Simbolo sorgente assente")?;
        if src.svg.is_none() && src.image_asset.is_none() {
            return Err("Seleziona un elemento con un simbolo incorporato".into());
        }
        el.svg = src.svg.clone();
        el.image_asset = src.image_asset.clone();
        el.symbol_id = src.symbol_id.clone();
        el.concept_id = src.concept_id.clone();
        el.lemma = src.lemma.clone();
    }
    match p.preset.as_str() {
        "heading" => {
            el.style.bold = true;
            el.style.font_size = 7.;
            el.style.align = "left".into();
            el.action = Some(UniversalAction {
                action_type: "speak".into(),
                ..Default::default()
            })
        }
        "step" | "token" => {
            el.action = Some(UniversalAction {
                action_type: "toggle".into(),
                ..Default::default()
            });
        }
        "pair" => {
            let second = p
                .second
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or("Indica entrambe le parole")?;
            let mut cells = Vec::new();
            for (i, t) in [p.text.trim(), second].iter().enumerate() {
                let mut c = grid_cell(&format!("{}-c{}", p.id, i + 1), t, None, None);
                c.column = i as u32;
                c.row_span = 1;
                c.column_span = 1;
                c.style = el.style.clone();
                c.action = Some(UniversalAction {
                    action_type: "speak".into(),
                    ..Default::default()
                });
                cells.push(c);
            }
            el.grid = Some(GridData {
                rows: 1,
                columns: 2,
                cells,
                gap_mm: 4.,
                ..Default::default()
            });
            el.text.clear();
            el.spoken_text.clear();
            el.style.background.clear();
            el.style.border_width = 0.;
        }
        _ => {
            el.action = Some(UniversalAction::default());
        }
    }
    doc.page_mut(&p.page)
        .ok_or("Pagina assente")?
        .elements
        .push(el);
    Ok(())
}

pub(super) fn check_grids(old: &UniversalPage, new: &UniversalPage) -> Result<(), String> {
    for el in &old.elements {
        check_grid(el, new.elements.iter().find(|e| e.id == el.id))?;
    }
    Ok(())
}
pub(super) fn check_grid(
    el: &UniversalElement,
    replacement: Option<&UniversalElement>,
) -> Result<(), String> {
    let Some(grid) = &el.grid else { return Ok(()) };
    let next = replacement.and_then(|e| e.grid.as_ref());
    if let Some(g) = next {
        if (grid.rows, grid.columns) != (g.rows, g.columns) {
            return Err("Per ridimensionare usa update_grid senza cells".into());
        }
    }
    check_cells(grid, next.map(|g| g.cells.as_slice()), el.locked)
}
pub(super) fn check_cells(
    grid: &GridData,
    next: Option<&[GridCell]>,
    protected: bool,
) -> Result<(), String> {
    for c in &grid.cells {
        let after = next.and_then(|g| g.iter().find(|v| v.id == c.id));
        if (after.is_none() && !removable(c))
            || ((locked(c) || protected)
                && serde_json::to_value(c).ok() != after.and_then(|a| serde_json::to_value(a).ok()))
        {
            return Err(format!(
                "La modifica eliminerebbe o altererebbe la cella protetta o compilata {}",
                c.id
            ));
        }
    }
    Ok(())
}

pub(super) fn cut(el: &RenderedElement) -> bool {
    el.visible && el.metadata.get("cut_zone") == Some(&Value::Bool(true))
}
pub(super) fn cut_marks(el: &RenderedElement) -> String {
    let (x, y, w, h, r) = (el.x_mm, el.y_mm, el.w_mm, el.h_mm, el.rotation);
    let (cx, cy) = (w / 2., h / 2.);
    let scissors = if w >= 9. && y >= 4. {
        r#"<g transform="translate(2 -2)" stroke-width="0.28"><circle cx="0" cy="-0.6" r="0.55"/><circle cx="0" cy="0.6" r="0.55"/><path d="M.5 -.45 L4 .75 M.5 .45 L4 -.75"/></g>"#
    } else {
        ""
    };
    format!(
        r##"<g data-cut-zone="{}" transform="translate({x} {y}) rotate({r} {cx} {cy})" fill="none" stroke="#111111"><rect width="{w}" height="{h}" stroke-width="0.3" stroke-dasharray="2 1"/>{scissors}</g>"##,
        escape_xml(&el.id)
    )
}
pub(super) fn cut_warnings(
    elements: &[RenderedElement],
    width: f32,
    height: f32,
    warnings: &mut Vec<String>,
) {
    for el in elements.iter().filter(|e| cut(e)) {
        let [x, y, right, bottom] = bounds(el);
        if x < 8. || y < 8. || right > width - 8. || bottom > height - 8. {
            warnings.push(format!("{} · ritaglio a meno di 8 mm dal bordo", el.id))
        }
        if let Some(other) = elements.iter().find(|e| {
            e.visible && e.id != el.id && overlaps([x, y - 3.5, right, bottom], bounds(e))
        }) {
            warnings.push(format!(
                "{} · verificare il ritaglio vicino a {}",
                el.id, other.id
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn blank(layout: &str) -> UniversalDocument {
        let mut d = build_document("sample", "Campione", "mixed", "A4", "portrait");
        d.pages.clear();
        add_grid_page(&mut d, "p", "Prova", 3, 2).unwrap();
        d.pages[0].layout = layout.into();
        d
    }
    fn insert_op(name: &str) -> DocumentCommand {
        serde_json::from_value(json!({"op":"insert_component","page":"p","id":"a","text":"Mela","preset":name,"second":if name=="pair"{Some("Pera")}else{None},"x_mm":30,"y_mm":40})).unwrap()
    }
    #[test]
    fn editable_components_keep_position() {
        for layout in ["flow", "grid", "absolute"] {
            for name in ["heading", "card", "step", "pair", "token"] {
                let d = blank(layout);
                let result = apply_transaction(&d, &[insert_op(name)]).unwrap();
                let el = &result.rendered.pages[0].elements[0];
                assert_eq!((el.x_mm, el.y_mm), (30., 40.));
                assert_eq!(el.metadata["component"]["id"], name);
                if name == "pair" {
                    assert_eq!(el.cells[1].text, "Pera");
                    assert_eq!(el.cells[1].id, "a-c2");
                }
                let mut other = insert_op("step");
                if let DocumentCommand::InsertComponent(p) = &mut other {
                    p.id = "b".into()
                }
                assert!(apply_transaction(&result.document, &[other]).is_err());
                assert!(d.pages[0].elements.is_empty());
            }
        }
    }
    #[test]
    fn guard_generic_patches() {
        let d = apply_transaction(&blank("grid"), &[insert_op("pair")])
            .unwrap()
            .document;
        for op in [
            json!({"op":"update_element","page":"p","id":"a","patch":{"grid":{"cells":[]}}}),
            json!({"op":"update_page","id":"p","patch":{"elements":[]}}),
            json!({"op":"update_document","patch":{"pages":[]}}),
            json!({"op":"update_grid","page":"p","id":"a","cells":[]}),
        ] {
            assert!(apply_transaction(&d, &[serde_json::from_value(op).unwrap()]).is_err());
        }
    }
    #[test]
    fn cut_geometry_in_pdf() {
        use std::io::Read;
        let cut = DocumentCommand::SetCutZone {
            page: "p".into(),
            id: "a".into(),
            enabled: true,
        };
        let result = apply_transaction(&blank("absolute"), &[insert_op("card"), cut]).unwrap();
        let svg = render_page_svg(&result.rendered.pages[0]);
        assert!(svg.contains("data-cut-zone=\"a\"") && svg.contains("stroke-dasharray=\"2 1\""));
        let pdf = crate::export::universal_pdf::build_pdf(&result.document, 2.).unwrap();
        let marker = b"/Subtype /Image /Width ";
        let at = pdf.windows(marker.len()).position(|v| v == marker).unwrap() + marker.len();
        let start = at + pdf[at..].windows(7).position(|v| v == b"stream\n").unwrap() + 7;
        let header = std::str::from_utf8(&pdf[at..start])
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>();
        let w = header[0].parse::<usize>().unwrap();
        let h = header[2].parse::<usize>().unwrap();
        let mut rgb = Vec::new();
        flate2::read::ZlibDecoder::new(&pdf[start..])
            .read_to_end(&mut rgb)
            .unwrap();
        assert_eq!(rgb.len(), w * h * 3);
        // Il bordo è blu. I tratti scuri neutri individuano il taglio.
        let mut limits = [210f32, 297., 0., 0.];
        for (i, p) in rgb.chunks_exact(3).enumerate() {
            let x = (i % w) as f32 * 210. / w as f32;
            let y = (i / w) as f32 * 297. / h as f32;
            // Escludi l'icona delle forbici, disegnata sopra il rettangolo tra 31 e 36 mm.
            if !(31.0..37.0).contains(&x) && p[0] < 65 && p[2] < 65 {
                limits[0] = limits[0].min(x);
                limits[1] = limits[1].min(y);
                limits[2] = limits[2].max(x);
                limits[3] = limits[3].max(y);
            }
        }
        for (v, target) in limits.into_iter().zip([30., 40., 78., 88.]) {
            assert!((v - target).abs() <= 0.5, "{limits:?}");
        }
    }
}
