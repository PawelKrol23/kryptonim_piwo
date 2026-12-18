//! Free-space analysis on a snapshot of the selected terrain layers (PIWO02).
use super::{
    AnalysisResult, AppError, BuiltinThinning, EditorSession, MaskConversionSource, MaskPolarity,
    analyze_level_map,
};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Receiver, TryRecvError},
};

#[derive(Debug, Default)]
pub(super) struct FreeSpaceState {
    pending: Option<Arc<AtomicBool>>,
    pub(super) source: Option<MaskConversionSource>,
}

impl FreeSpaceState {
    pub(super) fn cancel_pending(&mut self) {
        if let Some(token) = self.pending.take() {
            token.store(true, Ordering::Relaxed);
        }
    }
}

pub struct FreeSpaceAnalysis {
    source: MaskConversionSource,
    cancel: Arc<AtomicBool>,
    receiver: Receiver<Result<AnalysisResult, AppError>>,
}

impl FreeSpaceAnalysis {
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }
}

impl Drop for FreeSpaceAnalysis {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

impl EditorSession {
    /// A new request supersedes older handles, even for an identical input.
    pub fn start_free_space_analysis(
        &mut self,
        wake: impl FnOnce() + Send + 'static,
    ) -> Result<FreeSpaceAnalysis, String> {
        let map = self
            .current_map
            .clone()
            .ok_or_else(|| AppError::NoOpenDocument.to_string())?;
        let mut source = self.mask_source.clone();
        source.polarity = MaskPolarity::FreeSpace;
        let filters = self.preprocessing.clone();
        let (sender, receiver) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let token = cancel.clone();
        let input = source.clone();
        std::thread::Builder::new()
            .name("free-space".into())
            .spawn(move || {
                let result =
                    analyze_level_map(&map, &input, BuiltinThinning::GuoHall, &filters, &token);
                let _ = sender.send(result);
                wake();
            })
            .map_err(|e| format!("Nie można rozpocząć analizy wolnej przestrzeni ({e})."))?;
        self.free_space.cancel_pending();
        self.free_space.pending = Some(cancel.clone());
        self.mask_source = source.clone();
        Ok(FreeSpaceAnalysis {
            source,
            cancel,
            receiver,
        })
    }

    /// Return None while work is pending. Only install results matching the current input.
    pub fn poll_free_space_analysis(
        &mut self,
        job: &FreeSpaceAnalysis,
    ) -> Option<Result<(), String>> {
        // Versions can repeat after reopening a file. The token belongs to one request only.
        if !self
            .free_space
            .pending
            .as_ref()
            .is_some_and(|token| Arc::ptr_eq(token, &job.cancel))
        {
            return Some(Err("To żądanie analizy nie jest już aktualne.".into()));
        }
        let result = match job.receiver.try_recv() {
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => {
                return Some(Err("Przerwano analizę wolnej przestrzeni.".into()));
            }
            Ok(Err(err)) => return Some(Err(err.to_string())),
            Ok(Ok(result)) => result,
        };
        if self.mask_source != job.source
            || self.preprocessing != result.settings.preprocessing_steps
            || !self.current_map.as_ref().is_some_and(|map| {
                map.id().to_string() == result.source_id && map.version() == result.source_version
            })
        {
            return Some(Err(
                "Dane zmieniły się podczas analizy. Uruchom ją ponownie.".into(),
            ));
        }
        self.free_space.pending = None;
        self.free_space.source = Some(job.source.clone());
        self.last_analysis = Some(result);
        Some(Ok(()))
    }
}
