//! The elements of a page: the one at a point, or the smallest that holds a region, for the owner
//! to comment on it; and those that comments are on, found again as the page changes.
//!
//! They are found in a world of the client's own, as a search is (`find`): the page can neither read
//! what is looked for nor answer in its place.

use serde_json::{Value, json};

/// How long the page may look for them, in milliseconds: it draws nothing meanwhile.
const TIME: u64 = 2_000;

const WORLD: &str = "pluto-elements";

/// What both scripts stand on. A form gives its fields by their names before its own properties, and
/// a document its images: each property is asked of the browser's own prototype.
///
/// `read(element, part, gap)` gives `part` the texts in it, in order, whether the page's width
/// shows them or not, and calls `gap` where the page parts them.
///
/// `letters(element)` is the start of its text without its spaces, which depend on its layout: each
/// is read once. `saying(said)` tells of an element whether that is the text `said`, which `DESCRIBE`
/// cut: both read as many letters, however far apart these are in the file.
const COMMON: &str = r#"var E = Element.prototype, D = Document.prototype;
  function own(proto, name) {
    var get = Object.getOwnPropertyDescriptor(proto, name).get;
    return function (of) { return get.call(of); };
  }
  var up = own(Node.prototype, 'parentElement'), named = own(E, 'tagName');
  function tag(e) { return named(e).toLowerCase(); }
  function box(e) { return E.getBoundingClientRect.call(e); }
  function all(selector) {
    try { return Array.from(D.querySelectorAll.call(document, selector)); } catch (e) { return []; }
  }
  var first = own(Node.prototype, 'firstChild'), next = own(Node.prototype, 'nextSibling');
  var kind = own(Node.prototype, 'nodeType');
  var unseen = /^(script|style|noscript|template)$/;
  function read(e, part, gap) {
    var left = 1000;
    (function into(e, depth) {
      for (var node = first(e); node && left-- > 0; node = next(node)) {
        if (kind(node) === 3) { if (part(node.data.slice(0, 400)) === false) left = 0; }
        else if (kind(node) === 1 && depth < 100 && !unseen.test(tag(node))) {
          var parts = gap && (tag(node) === 'br' || !/^(inline|contents)$/.test(getComputedStyle(node).display));
          if (parts) gap();
          into(node, depth + 1);
          if (parts) gap();
        }
      }
    })(e, 0);
  }
  function bare(said) { return said.replace(/\s+/g, ''); }
  var known = new Map();
  function letters(e) {
    var said = known.get(e);
    if (said !== undefined) return said;
    said = '';
    read(e, function (part) { said += bare(part); return said.length < 80; });
    known.set(e, said = said.slice(0, 80));
    return said;
  }
  function saying(said) {
    var wanted = bare(said), whole = said.length < 79;
    return function (e) { return whole ? letters(e) === wanted : letters(e).startsWith(wanted); };
  }"#;

/// `(x, y, w, h, pick)`: describes the element at a point of the viewport, or the smallest that holds
/// the region of `w` by `h` from there: its box, a selector that finds it alone, its notable computed
/// styles (the fields of upstream's `ElementContextDetails`), its text, and its HTML when `pick`.
const DESCRIBE: &str = r#"(function (x, y, w, h, pick) {
  COMMON
  var classes = own(E, 'classList'), children = own(E, 'children'), body = own(D, 'body')(document);
  var el = D.elementFromPoint.call(document, x + (w || 0) / 2, y + (h || 0) / 2);
  if (!el) return null;
  function holds(e) {
    var r = box(e);
    return r.left <= x + 1 && r.top <= y + 1 && r.right >= x + w - 1 && r.bottom >= y + h - 1;
  }
  if (w) while (up(el) && el !== body && !holds(el)) el = up(el);
  // The start of its text, on one line; never half of a character.
  function text(e) {
    var said = '', count = 0;
    read(e, function (part) {
      said += part;
      count += bare(part).length;
      return count < 80;
    }, function () { said += ' '; });
    return said.replace(/\s+/g, ' ').trim().slice(0, 80).replace(/[\ud800-\udbff]$/, '');
  }
  function alone(selector) { return all(selector).length === 1; }
  function sel(e) {
    var parts = [];
    while (e && parts.length < 20) {
      if (parts.length >= 5 && alone(parts.join(' > '))) break;
      var id = E.getAttribute.call(e, 'id');
      id = id && id.length <= 200 ? '#' + CSS.escape(id) : '';
      if (id && alone(id)) { parts.unshift(id); break; }
      var s = CSS.escape(tag(e)) + Array.from(classes(e))
        .filter(function (c) { return c.length <= 100; }).slice(0, 2)
        .map(function (c) { return '.' + CSS.escape(c); }).join('');
      var p = up(e);
      if (p) {
        var same = Array.from(children(p)).filter(function (c) { return named(c) === named(e); });
        if (same.length > 1) s += ':nth-of-type(' + (same.indexOf(e) + 1) + ')';
      }
      parts.unshift(s);
      if (e === body) break;
      e = p;
    }
    return parts.join(' > ');
  }
  var cs = getComputedStyle(el);
  var keys = ['display', 'position', 'width', 'height', 'margin', 'padding', 'gap', 'font-family',
    'font-size', 'font-weight', 'line-height', 'color', 'background-color', 'background-image',
    'border', 'border-radius', 'box-shadow', 'text-align', 'grid-template-columns',
    'flex-direction', 'justify-content', 'align-items'];
  var unsaid = ['none', 'normal', 'auto', '0px', 'rgba(0, 0, 0, 0)'];
  var styles = keys.map(function (k) {
    var v = cs.getPropertyValue(k);
    return v && unsaid.indexOf(v) < 0 ? k + ': ' + v.slice(0, 300) + ';' : '';
  }).filter(Boolean).join('\n');
  var html = pick ? own(E, 'outerHTML')(el) : '';
  if (html.length > 4000) html = html.slice(0, 3999) + '…';
  var r = box(el);
  return {
    x: r.left, y: r.top, width: r.width, height: r.height,
    region: w ? { x: x, y: y, width: w, height: h } : null,
    scrollX: scrollX, scrollY: scrollY, pageWidth: innerWidth,
    tag: tag(el), selector: sel(el), html: html, styles: styles, text: text(el),
    title: own(D, 'title')(document).slice(0, 300) || null,
  };
})"#;

/// `(wanted, brought)`: where each `[id, selector, tag, text]` is, from the page's top left corner,
/// or null once its element is gone, then whether that has another text. The one named `brought` is
/// scrolled to first.
///
/// The element is the one that the selector finds with the same text; else the only one with that
/// tag and that text, which moved; else what the selector finds, whose text was changed, or that
/// took the place of the one that is gone.
const LOCATE: &str = r#"(function (wanted, brought) {
  COMMON
  var tags = {};
  function moved(name, said) {
    if (!said) return null;
    var alike = tags[name] = tags[name] || all(CSS.escape(name));
    var same = alike.filter(saying(said));
    return same.length === 1 ? same[0] : null;
  }
  function find(selector, name, said) {
    var found = all(selector).filter(function (e) { return tag(e) === name; });
    var same = found.filter(saying(said));
    return same[0] || moved(name, said) || found[0] || null;
  }
  var each = wanted.map(function (one) { return [one[0], find(one[1], one[2], one[3]), one[3]]; });
  each.forEach(function (one) {
    if (one[0] === brought && one[1]) {
      E.scrollIntoView.call(one[1], { block: 'center', inline: 'nearest', behavior: 'instant' });
    }
  });
  return each.map(function (one) {
    if (!one[1]) return [one[0], null, false];
    var r = box(one[1]);
    var place = { x: r.left + scrollX, y: r.top + scrollY, width: r.width, height: r.height };
    return [one[0], place, !saying(one[2])(one[1])];
  });
})"#;

/// What is looked for on a page.
pub(super) struct Lookup {
    pub(super) asked: u64,
    /// For each comment its name, then its element's selector, tag and text.
    pub(super) wanted: Value,
    pub(super) brought: Option<String>,
}

/// The answer to one: `None` when the page gave none, which says nothing of its elements.
#[derive(Clone, Debug, PartialEq)]
pub struct Located {
    pub asked: u64,
    pub places: Option<Value>,
}

/// What the pointer, or the owner's choice, asks about: the element at a point of the viewport, or the
/// one that holds the region of `size` from there.
#[derive(Clone, Copy)]
pub(super) struct Point {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) size: Option<(f32, f32)>,
    pub(super) pick: bool,
}

/// The parameters of `Runtime.evaluate` that describe what is at `point`, in `world`.
pub(super) fn describe(point: &Point, world: i64) -> Value {
    let Point { x, y, size, pick } = point;
    let (width, height) = size.unwrap_or_default();
    let script = DESCRIBE.replacen("COMMON", COMMON, 1);
    json!({
        "expression": format!("{script}({x},{y},{width},{height},{pick})"),
        "contextId": world,
        "returnByValue": true,
        "timeout": TIME,
    })
}

/// The parameters of `Page.createIsolatedWorld` for the page whose main frame is `frame`.
pub(super) fn world(frame: &str) -> Value {
    json!({"frameId": frame, "worldName": WORLD})
}

/// The parameters of `Runtime.evaluate` that look for them in `world`.
pub(super) fn locate(lookup: &Lookup, world: i64) -> Value {
    let script = LOCATE.replacen("COMMON", COMMON, 1);
    let (wanted, brought) = (&lookup.wanted, json!(lookup.brought));
    json!({
        "expression": format!("{script}({wanted},{brought})"),
        "contextId": world,
        "returnByValue": true,
        "timeout": TIME,
    })
}

/// What the browser's `message` says of the lookup `asked`.
pub(super) fn answer(asked: u64, message: &Value) -> Located {
    let value = &message["result"]["result"]["value"];
    let places = value.is_array().then(|| value.clone());
    Located { asked, places }
}

#[cfg(test)]
mod tests {
    use super::super::reach_tests::{Net, wait};
    use super::*;
    use crate::preview::{Preview, TabState};
    use pluto_core::library_made::comments::{Area, Places, Spot};

    const PAGE: &str = "/api/assets/t/page.html";

    /// Three cards alike, in a row or in a column by the page's width, low on the page.
    const CARDS: &str = r#"<!doctype html><title>Shop</title><style>
body{margin:0} header{height:900px} main{display:flex;gap:20px} .card{flex:1;height:200px}
p{margin:20px;height:40px} @media (max-width:500px){main{flex-direction:column} .card{flex:none} .wide{display:none}}
footer{height:900px}
</style><header></header><div><div><div><div><div><main>
<div class="card"><p>One</p></div><div class="card"><p>Two</p></div><div class="card"><p>Two</p></div>
<div class="card wide"><p>Four</p></div></main></div></div></div></div></div><footer>End</footer>"#;

    /// The same, after its agent wrote it again: a card more before the others, and no fourth.
    const LATER: &str = r#"<!doctype html><title>Shop</title><style>body{margin:0} p{margin:0;height:40px}
</style><div><main><div class="card"><p>New</p></div><div class="card"><p>One</p></div></main></div>"#;

    /// The cards, with other words in the first.
    const REWORDED: &str = r#"<!doctype html><title>Shop</title><div><div><div><div><div><main>
<div class="card"><p>First</p></div></main></div></div></div></div></div>"#;

    fn open(page: &str, width: u32) -> (Net, Preview) {
        let net = Net::new(&[(PAGE, "text/html", page)], &[]);
        let preview = net.browser();
        preview.open_render(1, net.address(PAGE));
        preview.resize(1, width, 600, 1.0);
        laid_out(&preview, width);
        (net, preview)
    }

    fn laid_out(preview: &Preview, width: u32) -> TabState {
        wait(preview, "layout", |tab| {
            preview.resize(1, width, 600, 1.0);
            !tab.loading
                && tab
                    .content_width
                    .is_some_and(|(laid, _)| laid == width as f32)
        })
    }

    fn picked(preview: &Preview, x: f32, y: f32, size: Option<(f32, f32)>) -> Spot {
        preview.inspect(1, x, y, size, true);
        wait(preview, "element", |tab| !tab.picked.is_empty());
        Spot::read(&preview.take_picked(1)[0]).expect("a spot")
    }

    /// Where each is now, by its number.
    fn located(preview: &Preview, asked: u64, spots: &[&Spot], brought: Option<&str>) -> Value {
        let each = spots.iter().enumerate().map(|(at, spot)| {
            let element = &spot.element;
            json!([at.to_string(), element.selector, element.tag, element.text])
        });
        preview.locate(1, asked, each.collect(), brought.map(str::to_owned));
        let tab = wait(preview, "places", |tab| {
            tab.located.as_ref().is_some_and(|told| told.asked == asked)
        });
        tab.located.unwrap().places.expect("the page answered")
    }

    fn area(told: &Value, at: usize) -> Option<Area> {
        assert_eq!(told[at][0], at.to_string());
        Area::read(&told[at][1])
    }

    #[test]
    fn an_element_is_found_again_at_another_width_and_in_another_version() {
        let (net, preview) = open(CARDS, 860);
        // The page is scrolled by 700 to be pointed at.
        preview.evaluate(1, "scrollTo(0, 700)".into());
        wait(&preview, "scroll", |tab| tab.scroll.0 == 700.0);
        let one = picked(&preview, 40.0, 230.0, None);
        assert_eq!(
            (one.element.tag.as_str(), one.element.text.as_str()),
            ("p", "One")
        );
        assert_eq!((one.bounds.y, one.width), (920.0, 860.0));
        // Two that nothing but their place tells apart, then a part of the fourth card.
        let three = picked(&preview, 480.0, 230.0, None);
        let part = picked(&preview, 665.0, 205.0, Some((100.0, 90.0)));
        assert_eq!(
            (part.element.tag.as_str(), part.element.text.as_str()),
            ("div", "Four")
        );
        let (region, card) = (part.region.expect("a region"), part.bounds);
        let wanted = ((665.0 - card.x) / card.width, 100.0 / card.width);
        assert_eq!((region.x, region.width), wanted);
        let all = [&one, &three, &part];
        let told = located(&preview, 1, &all, None);
        for (at, spot) in all.iter().enumerate() {
            assert_eq!(area(&told, at), Some(spot.bounds), "{at}");
        }

        // One column: the third card is under the two others, and the fourth is hidden.
        preview.evaluate(1, "scrollTo(0, 0)".into());
        laid_out(&preview, 400);
        let told = located(&preview, 2, &all, None);
        assert_eq!(area(&told, 0).unwrap().y, 920.0);
        assert_eq!(area(&told, 1).unwrap().y, 920.0 + 2.0 * 220.0);
        assert_eq!(area(&told, 2).unwrap().width, 0.0, "hidden, and not gone");
        // Scrolled to, it is where it was.
        let brought = located(&preview, 3, &all, Some("1"));
        assert_eq!(
            (area(&brought, 0), area(&brought, 1)),
            (area(&told, 0), area(&told, 1))
        );
        wait(&preview, "scroll", |tab| tab.scroll.0 > 1_000.0);

        // Written again: the first is found by its text, further down, and the others are gone.
        drop((net, preview));
        let (_net, preview) = open(LATER, 860);
        let told = located(&preview, 4, &all, None);
        assert_eq!(area(&told, 0).unwrap().y, 40.0);
        let places = Places::read(&told).expect("places");
        assert_eq!(
            (told[1][1].is_null(), told[2][1].is_null()),
            (true, true),
            "{places:?}"
        );
        assert_eq!(told[0][2], false);
        drop((_net, preview));
        let (_net, preview) = open(REWORDED, 860);
        let told = located(&preview, 5, &[&one], None);
        assert!(told[0][1].is_object() && told[0][2] == true, "{told}");
    }

    /// A page that answers in the browser's place, by its scripts and by the names of its fields.
    const HOSTILE: &str = r#"<!doctype html><title>Shop</title><style>body{margin:0} p,form{margin:0;height:40px}</style>
<img name="querySelectorAll" hidden><form><input name="id"><input name="tagName"><input name="parentElement">
<input name="children"></form><p id="card">One</p><p id="card"></p><p id="card"></p>
<script>
document.elementFromPoint = Document.prototype.elementFromPoint = function () { return document.body; };
Element.prototype.getBoundingClientRect = function () { return { left: 7, top: 7, width: 7, height: 7 }; };
document.forms[0].style.backgroundImage = 'url(data:image/png;base64,' + 'A'.repeat(1e6) + ')';
document.forms[0].className = 'c'.repeat(1e6);
</script>"#;

    #[test]
    fn a_page_cannot_answer_in_the_browsers_place() {
        let (_net, preview) = open(HOSTILE, 860);
        let form = picked(&preview, 800.0, 20.0, None);
        assert_eq!(form.element.tag, "form");
        assert_eq!(form.element.selector, "body > form");
        assert_eq!((form.bounds.x, form.bounds.width), (0.0, 860.0));
        assert!(form.element.styles.len() < 5_000);
        // Three have the same id: each is found by its place.
        let cards = [60.0, 100.0, 140.0].map(|y| picked(&preview, 40.0, y, None));
        let told = located(&preview, 1, &cards.each_ref(), None);
        for (at, card) in cards.iter().enumerate() {
            assert_eq!(area(&told, at), Some(card.bounds), "{at}");
        }
        assert_eq!(cards[2].bounds.y, 120.0);
    }

    #[test]
    fn the_pointer_is_answered_where_it_stops() {
        let (net, preview) = open(CARDS, 860);
        preview.evaluate(1, "scrollTo(0, 700)".into());
        wait(&preview, "scroll", |tab| tab.scroll.0 == 700.0);
        for step in 0..200 {
            preview.inspect(1, 40.0 + step as f32 * 2.2, 230.0, None, false);
        }
        let tab = wait(&preview, "the last", |tab| {
            let at = tab.inspected.as_ref().map(|it| it["x"].as_f64());
            at.flatten().is_some_and(|x| x > 400.0)
        });
        let told = tab.inspected.expect("an element");
        assert_eq!((&told["text"], &told["html"]), (&json!("Two"), &json!("")));
        assert!(tab.picked.is_empty());
        // It is not said of the page that comes next.
        let documents = tab.documents;
        preview.navigate(1, format!("{}?next", net.address(PAGE)));
        let next = wait(&preview, "the next page", |tab| tab.documents > documents);
        assert_eq!(next.inspected, None);
    }

    #[test]
    fn a_text_reads_as_it_shows_and_is_the_same_at_any_width() {
        let page = r#"<!doctype html><meta charset="utf-8"><style>h1{margin:0} .price{display:block}
@media (max-width:500px){.long{display:none} .price{display:inline}}</style>
<h1>Buy <b>n</b>ow<span class="long"> and save</span><script>var no;</script><br>today<span
class="price">12 €</span><ul><li><a>Home</a></li><li><a>Pricing</a></li></ul></h1><p>One<br>Two</p>"#;
        let (_net, preview) = open(page, 860);
        let title = picked(&preview, 20.0, 20.0, Some((400.0, 10.0)));
        let said = "Buy now and save today 12 € Home Pricing";
        assert_eq!(title.element.text, said);
        laid_out(&preview, 400);
        let told = located(&preview, 1, &[&title], None);
        assert_eq!(told[0][2], false, "{told}");
        // Cut in the middle of a character of two halves, it is still found.
        let long = format!(
            "<!doctype html><meta charset=utf-8><p>{}</p>",
            "a".repeat(79) + &"\u{1f600}".repeat(9)
        );
        drop((_net, preview));
        let (_net, preview) = open(&long, 860);
        let part = picked(&preview, 10.0, 25.0, None);
        assert_eq!(part.element.text, "a".repeat(79));
        let told = located(&preview, 2, &[&part], None);
        assert_eq!(told[0][2], false, "{told}");
    }

    /// Lines and indentation are not read, however many: only the letters count.
    #[test]
    fn a_text_far_apart_in_its_file_is_the_same_until_the_page_changes() {
        let gap = "\n".repeat(150);
        let items: String = (0..40)
            .map(|at| format!("<li>{gap}<a>{gap}Entry {at}{gap}</a>{gap}</li>"))
            .collect();
        let page = format!("<!doctype html><style>ul{{margin:0}}</style><ul>{items}</ul>");
        let (_net, preview) = open(&page, 860);
        let list = picked(&preview, 20.0, 20.0, Some((400.0, 400.0)));
        assert_eq!(list.element.tag, "ul");
        assert!(list.element.text.starts_with("Entry 0 Entry 1 Entry 2 "));
        assert!(list.element.text.len() >= 79, "{}", list.element.text);
        let told = located(&preview, 1, &[&list], None);
        assert_eq!(told[0][2], false, "{told}");
    }

    #[test]
    fn what_a_page_wrote_stays_a_string_of_the_script() {
        let lookup = Lookup {
            asked: 1,
            wanted: json!([["a", "\"),alert(1)//", "p", "\u{2028}\\"]]),
            brought: Some("\");alert(2)//".into()),
        };
        let params = locate(&lookup, 9);
        let expression = params["expression"].as_str().expect("an expression");
        let call = expression.strip_prefix(&LOCATE.replacen("COMMON", COMMON, 1));
        let call = call.expect("the script first");
        let arguments = call.trim_start_matches('(').trim_end_matches(')');
        let read: Value = serde_json::from_str(&format!("[{arguments}]")).expect("plain values");
        assert_eq!(read, json!([lookup.wanted, "\");alert(2)//"]));
    }

    #[test]
    fn a_page_that_does_not_answer_says_nothing_of_its_elements() {
        for message in [
            json!({"error": {"message": "Execution was terminated"}}),
            json!({"result": {"result": {"type": "undefined"}}}),
            json!({"result": {"result": {"value": {"a": 1}}}}),
        ] {
            assert_eq!(answer(3, &message).places, None, "{message}");
        }
    }
}
