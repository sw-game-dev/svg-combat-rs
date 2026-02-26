//! SVG element creation and manipulation

use wasm_bindgen::JsCast;
use web_sys::{Element, SvgElement as WebSysSvgElement};

const SVG_NS: &str = "http://www.w3.org/2000/svg";

/// Builder for creating SVG elements
pub struct SvgBuilder {
    document: web_sys::Document,
}

impl SvgBuilder {
    pub fn new() -> Self {
        Self {
            document: crate::document(),
        }
    }

    /// Create an SVG element
    pub fn create_svg(&self, width: u32, height: u32) -> Result<SvgElement, String> {
        let svg = self
            .document
            .create_element_ns(Some(SVG_NS), "svg")
            .map_err(|_| "Failed to create SVG element")?;

        svg.set_attribute("width", &width.to_string())
            .map_err(|_| "Failed to set width")?;
        svg.set_attribute("height", &height.to_string())
            .map_err(|_| "Failed to set height")?;
        svg.set_attribute("viewBox", &format!("0 0 {} {}", width, height))
            .map_err(|_| "Failed to set viewBox")?;

        Ok(SvgElement { element: svg })
    }

    /// Create a rectangle
    pub fn create_rect(
        &self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) -> Result<SvgElement, String> {
        let rect = self
            .document
            .create_element_ns(Some(SVG_NS), "rect")
            .map_err(|_| "Failed to create rect")?;

        rect.set_attribute("x", &x.to_string())
            .map_err(|_| "Failed to set x")?;
        rect.set_attribute("y", &y.to_string())
            .map_err(|_| "Failed to set y")?;
        rect.set_attribute("width", &width.to_string())
            .map_err(|_| "Failed to set width")?;
        rect.set_attribute("height", &height.to_string())
            .map_err(|_| "Failed to set height")?;

        Ok(SvgElement { element: rect })
    }

    /// Create a circle
    pub fn create_circle(&self, cx: f32, cy: f32, r: f32) -> Result<SvgElement, String> {
        let circle = self
            .document
            .create_element_ns(Some(SVG_NS), "circle")
            .map_err(|_| "Failed to create circle")?;

        circle
            .set_attribute("cx", &cx.to_string())
            .map_err(|_| "Failed to set cx")?;
        circle
            .set_attribute("cy", &cy.to_string())
            .map_err(|_| "Failed to set cy")?;
        circle
            .set_attribute("r", &r.to_string())
            .map_err(|_| "Failed to set r")?;

        Ok(SvgElement { element: circle })
    }

    /// Create a path
    pub fn create_path(&self, d: &str) -> Result<SvgElement, String> {
        let path = self
            .document
            .create_element_ns(Some(SVG_NS), "path")
            .map_err(|_| "Failed to create path")?;

        path.set_attribute("d", d)
            .map_err(|_| "Failed to set path data")?;

        Ok(SvgElement { element: path })
    }

    /// Create a group element
    pub fn create_group(&self) -> Result<SvgElement, String> {
        let g = self
            .document
            .create_element_ns(Some(SVG_NS), "g")
            .map_err(|_| "Failed to create group")?;

        Ok(SvgElement { element: g })
    }

    /// Create a text element
    pub fn create_text(&self, x: f32, y: f32, text: &str) -> Result<SvgElement, String> {
        let text_elem = self
            .document
            .create_element_ns(Some(SVG_NS), "text")
            .map_err(|_| "Failed to create text")?;

        text_elem
            .set_attribute("x", &x.to_string())
            .map_err(|_| "Failed to set x")?;
        text_elem
            .set_attribute("y", &y.to_string())
            .map_err(|_| "Failed to set y")?;
        text_elem.set_text_content(Some(text));

        Ok(SvgElement { element: text_elem })
    }
}

impl Default for SvgBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Wrapper around SVG elements
pub struct SvgElement {
    element: Element,
}

impl SvgElement {
    pub fn set_fill(&self, color: &str) -> Result<(), String> {
        self.element
            .set_attribute("fill", color)
            .map_err(|_| "Failed to set fill".to_string())
    }

    pub fn set_stroke(&self, color: &str) -> Result<(), String> {
        self.element
            .set_attribute("stroke", color)
            .map_err(|_| "Failed to set stroke".to_string())
    }

    pub fn set_stroke_width(&self, width: f32) -> Result<(), String> {
        self.element
            .set_attribute("stroke-width", &width.to_string())
            .map_err(|_| "Failed to set stroke-width".to_string())
    }

    pub fn set_opacity(&self, opacity: f32) -> Result<(), String> {
        self.element
            .set_attribute("opacity", &opacity.to_string())
            .map_err(|_| "Failed to set opacity".to_string())
    }

    pub fn set_transform(&self, transform: &str) -> Result<(), String> {
        self.element
            .set_attribute("transform", transform)
            .map_err(|_| "Failed to set transform".to_string())
    }

    pub fn set_class(&self, class: &str) -> Result<(), String> {
        self.element
            .set_attribute("class", class)
            .map_err(|_| "Failed to set class".to_string())
    }

    pub fn set_id(&self, id: &str) -> Result<(), String> {
        self.element
            .set_attribute("id", id)
            .map_err(|_| "Failed to set id".to_string())
    }

    pub fn append_child(&self, child: &SvgElement) -> Result<(), String> {
        self.element
            .append_child(&child.element)
            .map_err(|_| "Failed to append child".to_string())?;
        Ok(())
    }

    pub fn remove_child(&self, child: &SvgElement) -> Result<(), String> {
        self.element
            .remove_child(&child.element)
            .map_err(|_| "Failed to remove child".to_string())?;
        Ok(())
    }

    pub fn element(&self) -> &Element {
        &self.element
    }

    pub fn as_html_element(&self) -> Option<web_sys::HtmlElement> {
        self.element.dyn_ref::<web_sys::HtmlElement>().cloned()
    }

    pub fn as_svg_element(&self) -> Option<WebSysSvgElement> {
        self.element.dyn_ref::<WebSysSvgElement>().cloned()
    }
}
