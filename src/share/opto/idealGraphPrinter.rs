/* Port of OpenJDK 25 HotSpot opto/idealGraphPrinter (share/opto/idealGraphPrinter.{hpp,cpp}) */
/// IdealGraphVisualizer (IGV) XML graph exporter (`IdealGraphPrinter`).
#[derive(Clone, Debug, Default)]
pub struct IdealGraphPrinter {
    pub xml: String,
}
impl IdealGraphPrinter {
    pub fn begin_graph(&mut self, name: &str) {
        self.xml.push_str(&format!("<graph name=\"{name}\">\n"));
    }
    pub fn end_graph(&mut self) {
        self.xml.push_str("</graph>\n");
    }
}
