export type RatingCategory = 'excellent' | 'good' | 'satisfactory' | 'blacklist';

export const categoryLabels: Record<RatingCategory, string> = {
    excellent: 'Отлично',
    good: 'Хорошо',
    satisfactory: 'Удовлетворительно',
    blacklist: 'Блэклист',
};

export const categoryColors: Record<RatingCategory, string> = {
    excellent: '#16803e',
    good: '#65a30d',
    satisfactory: '#d4a017',
    blacklist: '#b42330',
};

export const categoryClasses: Record<RatingCategory, string> = {
    excellent: 'bg-[#eaf7ed] text-[#166534]',
    good: 'bg-[#f0f8df] text-[#4d7c0f]',
    satisfactory: 'bg-[#fefce8] text-[#a16207]',
    blacklist: 'bg-[#fff1f2] text-[#b42330]',
};

export function formatRating(value: number | null | undefined): string {
    return value == null
        ? '—'
        : `${value.toLocaleString('ru-RU', { minimumFractionDigits: 1, maximumFractionDigits: 1 })}%`;
}

export function formatDate(value: string | null | undefined): string {
    if (!value) return '—';
    const dateOnly = value.slice(0, 10);
    const [year, month, day] = dateOnly.split('-').map(Number);
    if (!year || !month || !day) return value;
    return new Intl.DateTimeFormat('ru-RU', { day: 'numeric', month: 'short', year: 'numeric' }).format(
        new Date(year, month - 1, day),
    );
}
