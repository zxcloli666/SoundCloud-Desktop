export type CardFields = {
  number: string;
  expiry: string;
  cvv: string;
};

export type CardBrand = 'mir' | 'visa' | 'mc' | 'amex' | 'unionpay';

export const EMPTY_CARD: CardFields = { number: '', expiry: '', cvv: '' };

function digitsOf(raw: string): string {
  return raw.replace(/\D/g, '');
}

export function brandOf(number: string): CardBrand | null {
  const d = digitsOf(number);
  if (/^2(20[0-4])/.test(d)) return 'mir';
  if (/^(5[1-5]|222[1-9]|22[3-9]|2[3-6]|27[01]|2720)/.test(d)) return 'mc';
  if (/^3[47]/.test(d)) return 'amex';
  if (/^62/.test(d)) return 'unionpay';
  if (d.startsWith('4')) return 'visa';
  return null;
}

export function cvvLength(number: string): number {
  return brandOf(number) === 'amex' ? 4 : 3;
}

export function formatCardNumber(raw: string): string {
  const d = digitsOf(raw).slice(0, 19);
  if (brandOf(d) === 'amex') {
    return [d.slice(0, 4), d.slice(4, 10), d.slice(10, 15)].filter(Boolean).join(' ');
  }
  return d.replace(/(.{4})/g, '$1 ').trim();
}

export function formatCardExpiry(raw: string, previous = ''): string {
  const d = digitsOf(raw).slice(0, 4);
  if (d.length === 0) return '';
  const month = d.length === 1 && d > '1' ? `0${d}` : d.slice(0, 2);
  const rest = d.length === 1 && d > '1' ? '' : d.slice(2);
  if (rest) return `${month}/${rest}`;
  const deleting = raw.length < previous.length;
  return month.length === 2 && !deleting ? `${month}/` : month;
}

export function formatCardCvv(raw: string, number: string): string {
  return digitsOf(raw).slice(0, cvvLength(number));
}
