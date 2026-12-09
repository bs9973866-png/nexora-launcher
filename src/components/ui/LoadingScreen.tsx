import { motion } from 'framer-motion';
import { useEffect, useState } from 'react';

const LOADING_MESSAGES = [
  'Initializing launcher core...',
  'Loading profiles...',
  'Connecting to Modrinth...',
  'Preparing your workspace...',
  'Almost ready...',
];

export function LoadingScreen({ done }: { done: boolean }) {
  const [msgIndex, setMsgIndex] = useState(0);
  const [progress, setProgress] = useState(0);

  useEffect(() => {
    const interval = setInterval(() => {
      setMsgIndex(i => (i + 1) % LOADING_MESSAGES.length);
    }, 350);

    const progressInterval = setInterval(() => {
      setProgress(p => Math.min(p + Math.random() * 15, 95));
    }, 200);

    return () => {
      clearInterval(interval);
      clearInterval(progressInterval);
    };
  }, []);

  return (
    <motion.div
      initial={{ opacity: 1 }}
      animate={{ opacity: done ? 0 : 1 }}
      transition={{ duration: 0.5, ease: 'easeInOut' }}
      style={{
        position: 'fixed',
        top: 'var(--titlebar-height)',
        left: 0, right: 0, bottom: 0,
        pointerEvents: done ? 'none' : 'auto',
        display: 'flex',
        flexDirection: 'column',
        alignItems: 'center',
        justifyContent: 'center',
        background: '#050505',
        zIndex: 1000,
        gap: 32,
      }}
    >
      {/* Background glow */}
      <div style={{
        position: 'absolute',
        width: 400,
        height: 400,
        borderRadius: '50%',
        background: 'radial-gradient(circle, rgba(255,255,255,0.03) 0%, transparent 70%)',
        filter: 'blur(60px)',
        pointerEvents: 'none',
      }} />

      {/* Logo */}
      <motion.div
        initial={{ scale: 0.7, opacity: 0 }}
        animate={{ scale: 1, opacity: 1 }}
        transition={{ duration: 0.8, ease: [0.34, 1.56, 0.64, 1] }}
        style={{ position: 'relative' }}
      >
        {/* Rotating ring */}
        <motion.div
          animate={{ rotate: 360 }}
          transition={{ duration: 8, repeat: Infinity, ease: 'linear' }}
          style={{
            position: 'absolute',
            inset: -16,
            borderRadius: '50%',
            border: '1px solid transparent',
            borderTopColor: 'rgba(255,255,255,0.2)',
            borderRightColor: 'rgba(255,255,255,0.05)',
          }}
        />
        <motion.div
          animate={{ rotate: -360 }}
          transition={{ duration: 12, repeat: Infinity, ease: 'linear' }}
          style={{
            position: 'absolute',
            inset: -8,
            borderRadius: '50%',
            border: '1px solid transparent',
            borderBottomColor: 'rgba(255,255,255,0.15)',
            borderLeftColor: 'rgba(255,255,255,0.03)',
          }}
        />
        
        <img
          src="/nexora-logo.png"
          alt="NEXORA"
          style={{
            width: 120,
            height: 120,
            objectFit: 'contain',
            filter: 'drop-shadow(0 0 24px rgba(255,255,255,0.15))',
          }}
        />
      </motion.div>

      {/* Title */}
      <motion.div
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ delay: 0.3, duration: 0.6 }}
        style={{ textAlign: 'center' }}
      >
        <div style={{
          fontSize: 32,
          fontWeight: 900,
          letterSpacing: '0.3em',
          color: 'rgba(255,255,255,0.95)',
          textTransform: 'uppercase',
          marginBottom: 6,
        }}>
          NEXORA
        </div>
        <div style={{
          fontSize: 12,
          letterSpacing: '0.15em',
          color: 'rgba(255,255,255,0.35)',
          textTransform: 'uppercase',
        }}>
          Minecraft Launcher
        </div>
      </motion.div>

      {/* Progress */}
      <motion.div
        initial={{ opacity: 0 }}
        animate={{ opacity: 1 }}
        transition={{ delay: 0.6 }}
        style={{ width: 280, display: 'flex', flexDirection: 'column', gap: 10 }}
      >
        <div style={{
          height: 2,
          background: 'rgba(255,255,255,0.07)',
          borderRadius: 2,
          overflow: 'hidden',
        }}>
          <motion.div
            animate={{ width: `${progress}%` }}
            transition={{ duration: 0.4, ease: 'easeOut' }}
            style={{
              height: '100%',
              background: 'linear-gradient(90deg, rgba(255,255,255,0.4), rgba(255,255,255,0.8))',
              borderRadius: 2,
            }}
          />
        </div>
        
        <motion.div
          key={msgIndex}
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={{ opacity: 0 }}
          transition={{ duration: 0.2 }}
          style={{
            fontSize: 11,
            color: 'rgba(255,255,255,0.3)',
            textAlign: 'center',
            letterSpacing: '0.05em',
          }}
        >
          {LOADING_MESSAGES[msgIndex]}
        </motion.div>
      </motion.div>

      {/* Version */}
      <motion.div
        initial={{ opacity: 0 }}
        animate={{ opacity: 1 }}
        transition={{ delay: 1 }}
        style={{
          position: 'absolute',
          bottom: 20,
          fontSize: 11,
          color: 'rgba(255,255,255,0.15)',
          letterSpacing: '0.08em',
        }}
      >
        v1.0.0
      </motion.div>
    </motion.div>
  );
}
