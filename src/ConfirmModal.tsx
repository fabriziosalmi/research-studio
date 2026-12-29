import { AlertTriangle, Archive, Trash2, X } from "lucide-react";

interface ConfirmModalProps {
  title: string;
  message: string;
  confirmLabel: string;
  cancelLabel: string;
  backupLabel?: string;
  onBackup?: () => void;
  onConfirm: () => void;
  onCancel: () => void;
}

export function ConfirmModal({
  title,
  message,
  confirmLabel,
  cancelLabel,
  backupLabel,
  onBackup,
  onConfirm,
  onCancel,
}: ConfirmModalProps) {
  return (
    <div className="modal-backdrop" onClick={onCancel}>
      <div
        className="modal"
        role="alertdialog"
        aria-modal="true"
        aria-label={title}
        onClick={(e) => e.stopPropagation()}
      >
        <div className="modal-header">
          <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
            <AlertTriangle size={20} color="var(--danger)" />
            <h3>{title}</h3>
          </div>
          <button
            className="icon-btn"
            style={{ borderColor: "transparent" }}
            onClick={onCancel}
            aria-label={cancelLabel}
          >
            <X size={16} />
          </button>
        </div>

        <p style={{ margin: "0 0 16px", fontSize: 13.5, color: "var(--text-muted)", whiteSpace: "pre-line" }}>
          {message}
        </p>

        <div className="modal-actions" style={{ justifyContent: "space-between" }}>
          <div>
            {onBackup && backupLabel && (
              <button className="btn btn-sm" onClick={onBackup}>
                <Archive size={14} /> {backupLabel}
              </button>
            )}
          </div>
          <div className="action-bar">
            <button className="btn" onClick={onCancel}>
              {cancelLabel}
            </button>
            <button
              className="btn"
              style={{
                background: "var(--danger)",
                borderColor: "var(--danger)",
                color: "#fff",
              }}
              onClick={onConfirm}
            >
              <Trash2 size={14} /> {confirmLabel}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
