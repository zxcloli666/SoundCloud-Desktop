import { memo } from 'react';
import { rpc } from '../../../core';
import type { RecapData, RecapQuizState } from '../../../core/gen/rpc';
import { useT } from '../../../i18n';
import { Avatar, CheckIcon, imageProxyUrl, MusicNoteIcon, SafeImg } from '../../../ui';

export const ActQuiz = memo(function ActQuiz({
  data,
  quizState,
  kind,
}: {
  data: RecapData;
  quizState: RecapQuizState;
  kind: 'track' | 'artist';
}) {
  const t = useT();
  const quiz = data.quiz;
  if (!quiz) return null;

  const pickTrack = (choice: string) => {
    void rpc('ui.recap_quiz_pick', { kind: 'track', choice }).catch(() => {});
  };
  const pickArtist = (choice: string) => {
    void rpc('ui.recap_quiz_pick', { kind: 'artist', choice }).catch(() => {});
  };

  if (kind === 'track') {
    const picked = quizState.trackPick;
    const isRight = picked === quiz.correctTrackUrn;
    const winner = quiz.topTrackChoices.find((c) => c.urn === quiz.correctTrackUrn);
    return (
      <div className="rc-act rc-act--quiz" onPointerDown={(e) => e.stopPropagation()}>
        <div className="rc-eyebrow">{t('recapQuizEyebrow')}</div>
        <h2 className="rc-title">{t('recapQuizTrackPrompt', { year: data.year })}</h2>
        <div className="rc-quiz-grid">
          {quiz.topTrackChoices.map((opt) => {
            const art = imageProxyUrl(opt.artworkUrl ?? null, 't200x200');
            const isCorrectOpt = opt.urn === quiz.correctTrackUrn;
            const isPickedOpt = picked === opt.urn;
            let cls = 'rc-quiz-opt';
            if (picked) {
              if (isCorrectOpt) cls += ' is-correct';
              else if (isPickedOpt) cls += ' is-wrong';
              else cls += ' is-dim';
            }
            return (
              <button
                key={opt.urn}
                type="button"
                className={cls}
                disabled={Boolean(picked)}
                onClick={() => pickTrack(opt.urn)}
              >
                <span className="rc-quiz-opt__art">
                  {art ? (
                    <SafeImg src={art} alt="" decoding="async" />
                  ) : (
                    <MusicNoteIcon size={16} />
                  )}
                </span>
                <span className="rc-quiz-opt__copy">
                  <span className="rc-quiz-opt__name">{opt.title}</span>
                  <span className="rc-quiz-opt__sub">{opt.artistName}</span>
                </span>
                {picked && isCorrectOpt && <CheckIcon size={16} />}
              </button>
            );
          })}
        </div>
        {picked && winner && (
          <div className={isRight ? 'rc-quiz-result is-win' : 'rc-quiz-result'}>
            <strong>{isRight ? t('recapQuizRight') : t('recapQuizWrong')}</strong> ·{' '}
            {t('recapQuizReveal', { name: `${winner.artistName} - ${winner.title}` })}
          </div>
        )}
      </div>
    );
  }

  const picked = quizState.artistPick;
  const isRight = picked === quiz.correctArtistKey;
  const winner = quiz.topArtistChoices.find((c) => c.artistKey === quiz.correctArtistKey);
  return (
    <div className="rc-act rc-act--quiz" onPointerDown={(e) => e.stopPropagation()}>
      <div className="rc-eyebrow">{t('recapQuizEyebrow')}</div>
      <h2 className="rc-title">{t('recapQuizArtistPrompt')}</h2>
      <div className="rc-quiz-grid">
        {quiz.topArtistChoices.map((opt) => {
          const isCorrectOpt = opt.artistKey === quiz.correctArtistKey;
          const isPickedOpt = picked === opt.artistKey;
          let cls = 'rc-quiz-opt';
          if (picked) {
            if (isCorrectOpt) cls += ' is-correct';
            else if (isPickedOpt) cls += ' is-wrong';
            else cls += ' is-dim';
          }
          return (
            <button
              key={opt.artistKey}
              type="button"
              className={cls}
              disabled={Boolean(picked)}
              onClick={() => pickArtist(opt.artistKey)}
            >
              <Avatar
                src={imageProxyUrl(opt.avatarUrl ?? null, 't200x200')}
                alt={opt.name}
                size={40}
              />
              <span className="rc-quiz-opt__copy">
                <span className="rc-quiz-opt__name">{opt.name}</span>
              </span>
              {picked && isCorrectOpt && <CheckIcon size={16} />}
            </button>
          );
        })}
      </div>
      {picked && winner && (
        <div className={isRight ? 'rc-quiz-result is-win' : 'rc-quiz-result'}>
          <strong>{isRight ? t('recapQuizRight') : t('recapQuizWrong')}</strong> ·{' '}
          {t('recapQuizReveal', { name: winner.name })}
        </div>
      )}
    </div>
  );
});
