//! Contenedor de ventanas de nivel superior (HWND): lista ordenada, sin duplicados,
//! con una sola fuente de verdad de longitud (Vec).
//!
//! Reemplaza `windows_add` / `windows_del` de baseline src/virgo.c:141-166 y la
//! gestion de `Windows` de src/virgo.c:23-26.
//! Cada fix lleva un comentario `// baseline src/virgo.c:NNN-MMM` para trazabilidad.

use crate::ffi::structs::HWND;

/// Tipo nativo de ventana de Windows (un puntero opaco).
pub type NativeWindow = HWND;

/// Lista ordenada de ventanas sin duplicados. `items` es la unica fuente de
/// verdad de la longitud: no hay contador paralelo (fix B-03).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowList {
    items: Vec<NativeWindow>,
}

impl WindowList {
    /// Crea una lista vacia.
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    /// Numero de ventanas en la lista (unica fuente de verdad).
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// `true` si no hay ventanas.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Vista de solo lectura de las ventanas.
    pub fn as_slice(&self) -> &[NativeWindow] {
        &self.items
    }

    /// `true` si la ventana ya esta en la lista.
    pub fn contains(&self, hwnd: NativeWindow) -> bool {
        self.items.contains(&hwnd)
    }

    /// Inserta `hwnd` al final si no existe. Idempotente: retorna `false` si ya
    //  estaba (no hay duplicados).
    /// Reemplaza `windows_add` de baseline src/virgo.c:141-149 (fix B-03).
    pub fn add(&mut self, hwnd: NativeWindow) -> bool {
        if self.contains(hwnd) {
            return false;
        }
        self.items.push(hwnd);
        true
    }

    /// Borra la primera ocurrencia de `hwnd` preservando el orden. Retorna
    /// `false` si no estaba.
    /// Reemplaza `windows_del` de baseline src/virgo.c:151-166 (fix B-01:
    /// nunca borra iterando hacia atras; usa Vec::remove por posicion).
    pub fn remove(&mut self, hwnd: NativeWindow) -> bool {
        if let Some(pos) = self.items.iter().position(|&w| w == hwnd) {
            self.items.remove(pos);
            true
        } else {
            false
        }
    }

    /// Elimina todas las ventanas para las cuales `is_dead` devuelve `true`,
    /// en un solo recorrido (sin índices que se desplazan). Retorna cuantas
    /// se eliminaron.
    /// Reemplaza el segundo bucle de `virgo_update` de baseline
    /// src/virgo.c:206-228 (fix B-01: recorrido seguro, sin saltarse elementos).
    pub fn remove_dead<F>(&mut self, mut is_dead: F) -> usize
    where
        F: FnMut(NativeWindow) -> bool,
    {
        let before = self.items.len();
        self.items.retain(|w| !is_dead(*w));
        before - self.items.len()
    }

    /// Vacía la lista.
    pub fn clear(&mut self) {
        self.items.clear();
    }

    /// Capacidad reservada del contenedor.
    pub fn capacity(&self) -> usize {
        self.items.capacity()
    }
}

impl Default for WindowList {
    fn default() -> Self {
        Self::new()
    }
}
