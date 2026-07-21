import React from 'react';

interface LoadingSpinnerProps {
  size?: 'small' | 'medium' | 'large';
  message?: string;
}

export const LoadingSpinner: React.FC<LoadingSpinnerProps> = ({
  size = 'medium',
  message,
}) => {
  const sizeMap = {
    small: 20,
    medium: 40,
    large: 60,
  };

  const dimension = sizeMap[size];

  return (
    <div style={{
      display: 'flex',
      flexDirection: 'column',
      alignItems: 'center',
      justifyContent: 'center',
      gap: 12,
      padding: 24,
    }}>
      <div
        style={{
          width: dimension,
          height: dimension,
          border: '3px solid var(--border-color, #e0e0e0)',
          borderTopColor: 'var(--accent-color, #646cff)',
          borderRadius: '50%',
          animation: 'spin 0.8s linear infinite',
        }}
      />
      {message && (
        <p style={{
          color: 'var(--text-secondary, #888)',
          fontSize: 14,
          margin: 0,
        }}>
          {message}
        </p>
      )}
      <style>{`
        @keyframes spin {
          to { transform: rotate(360deg); }
        }
      `}</style>
    </div>
  );
};
