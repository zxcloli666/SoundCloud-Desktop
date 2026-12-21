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
    const picked = quizState.track_pick;
    const isRight = picked === quiz.correct_track_urn;
    const winner = quiz.top_track_choices.find((c) => c.urn === quiz.correct_track_urn);
    return (
      <div className="rc-act rc-act--quiz" onPointerDown={(e) => e.stopPropagation()}>
        <div className="rc-eyebrow">{t('recapQuizEyebrow')}</div>
        <h2 className="rc-title">{t('recapQuizTrackPrompt', { year: data.year })}</h2>
        <div className="rc-quiz-grid">
          {quiz.top_track_choices.map((opt) => {
            const art = imageProxyUrl(opt.artwork_url ?? null, 't200x200');
            const isCorrectOpt = opt.urn === quiz.correct_track_urn;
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
                  <span className="rc-quiz-opt__sub">{opt.artist_name}</span>
                </span>
                {picked && isCorrectOpt && <CheckIcon size={16} />}
              </button>
            );
          })}
        </div>
        {picked && winner && (
          <div className={isRight ? 'rc-quiz-result is-win' : 'rc-quiz-result'}>
            <strong>{isRight ? t('recapQuizRight') : t('recapQuizWrong')}</strong> ·{' '}
            {t('recapQuizReveal', { name: `${winner.artist_name} - ${winner.title}` })}
          </div>
        )}
      </div>
    );
  }

  const picked = quizState.artist_pick;
  const isRight = picked === quiz.correct_artist_key;
  const winner = quiz.top_artist_choices.find((c) => c.artist_key === quiz.correct_artist_key);
  return (
    <div className="rc-act rc-act--quiz" onPointerDown={(e) => e.stopPropagation()}>
      <div className="rc-eyebrow">{t('recapQuizEyebrow')}</div>
      <h2 className="rc-title">{t('recapQuizArtistPrompt')}</h2>
      <div className="rc-quiz-grid">
        {quiz.top_artist_choices.map((opt) => {
          const isCorrectOpt = opt.artist_key === quiz.correct_artist_key;
          const isPickedOpt = picked === opt.artist_key;
          let cls = 'rc-quiz-opt';
          if (picked) {
            if (isCorrectOpt) cls += ' is-correct';
            else if (isPickedOpt) cls += ' is-wrong';
            else cls += ' is-dim';
          }
          return (
            <button
              key={opt.artist_key}
              type="button"
              className={cls}
              disabled={Boolean(picked)}
              onClick={() => pickArtist(opt.artist_key)}
            >
              <Avatar
                src={imageProxyUrl(opt.avatar_url ?? null, 't200x200')}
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
