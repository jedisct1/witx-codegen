use std::io::Write;

use super::*;

pub struct Tuple;

impl Tuple {
    pub fn name_for(tuple_members: &[ASTupleMember]) -> String {
        format!(
            "WasiTuple{}{}",
            tuple_members.len(),
            tuple_members
                .iter()
                .map(|member| member.type_.to_string())
                .collect::<Vec<_>>()
                .join("_")
        )
    }
}

impl RustGenerator {
    pub fn define_as_tuple<T: Write>(
        w: &mut PrettyWriter<T>,
        name: &str,
        members: &[ASTupleMember],
    ) -> Result<(), Error> {
        w.write_line("#[repr(C)]")?
            .write_line("#[derive(Copy, Clone, Debug)]")?
            .write_line(format!("pub struct {} {{ // -- Tuple", name.as_type()))?;
        {
            let mut w = w.new_block();
            for (i, member) in members.iter().enumerate() {
                let member_type = member.type_.as_ref();
                w.write_line(format!("pub v{}: {},", i, member_type.as_lang()))?;
            }
        }
        w.write_line("}")?.eob()?;

        let offsets: Vec<_> = members
            .iter()
            .enumerate()
            .map(|(i, member)| (format!("v{}", i), member.offset))
            .collect();
        write_layout_assertion(w, &name.as_type(), &offsets, None)
    }
}
