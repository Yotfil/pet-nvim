//! Fecha y hora locales, tal como las da la capa de plataforma.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FechaHora {
    pub anio: i32,
    pub mes: u8,
    pub dia: u8,
    pub hora: u8,
    pub minuto: u8,
    pub segundo: u8,
}

impl FechaHora {
    /// `2026-11-14`
    pub fn fecha(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.anio, self.mes, self.dia)
    }

    /// `2026-11-14 09:05`
    pub fn fecha_y_hora(&self) -> String {
        format!("{} {:02}:{:02}", self.fecha(), self.hora, self.minuto)
    }

    pub fn segundos_del_dia(&self) -> u64 {
        u64::from(self.hora) * 3600 + u64::from(self.minuto) * 60 + u64::from(self.segundo)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn formatos() {
        let t = FechaHora { anio: 2026, mes: 3, dia: 7, hora: 9, minuto: 5, segundo: 30 };
        assert_eq!(t.fecha(), "2026-03-07");
        assert_eq!(t.fecha_y_hora(), "2026-03-07 09:05");
        assert_eq!(t.segundos_del_dia(), 9 * 3600 + 5 * 60 + 30);
    }
}
