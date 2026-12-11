const crypto = require('crypto');

function configuredBotSecret() {
    return String(process.env.DISCORD_BOT_SECRET ?? '').trim();
}

function digest(value) {
    return crypto.createHash('sha256').update(String(value)).digest();
}

function isAuthorizedBotRequest(req) {
    const expected = configuredBotSecret();
    const received = req.headers['x-bot-secret'];

    if (!expected || typeof received !== 'string' || received === '') {
        return false;
    }

    return crypto.timingSafeEqual(digest(received), digest(expected));
}

function requireBotSecret(req, res, next) {
    if (!configuredBotSecret()) {
        return res.status(503).json({ message: 'Bot webhook secret is not configured.' });
    }

    if (!isAuthorizedBotRequest(req)) {
        return res.status(403).json({ message: 'Forbidden' });
    }

    return next();
}

module.exports = {
    configuredBotSecret,
    isAuthorizedBotRequest,
    requireBotSecret,
};
